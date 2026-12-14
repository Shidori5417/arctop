//! Örnekleyici entegrasyon testleri (sahte kaynakla; zamanlama toleransları geniş).

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use arctop_core::sampler::{Sampler, sample_once};
use arctop_core::{Capabilities, Device, Driver, Metric, MetricSource, Snapshot, SysFs};

struct Fake {
    count: Arc<AtomicUsize>,
    probes: Arc<AtomicUsize>,
    _token: Arc<()>,
}

impl MetricSource for Fake {
    fn name(&self) -> &'static str {
        "fake"
    }
    fn probe(&mut self, _: &SysFs, _: &Device) -> Capabilities {
        self.probes.fetch_add(1, Ordering::SeqCst);
        Capabilities {
            fields: vec![("power_w", Metric::Value(()))],
        }
    }
    fn sample(&mut self, _: &SysFs, _: &Device, _: Instant, out: &mut Snapshot) {
        let n = self.count.fetch_add(1, Ordering::SeqCst);
        out.power_w = Metric::Value(n as f32);
    }
}

fn dev() -> Device {
    Device {
        card: 0,
        pci_slot: "0000:00:02.0".into(),
        device_id: 0,
        name: "t".into(),
        driver: Driver::I915,
    }
}

struct Rig {
    sampler: Sampler,
    rx: crossbeam_channel::Receiver<Snapshot>,
    count: Arc<AtomicUsize>,
    probes: Arc<AtomicUsize>,
    token: Arc<()>,
}

fn rig(interval: Duration) -> Rig {
    let count = Arc::new(AtomicUsize::new(0));
    let probes = Arc::new(AtomicUsize::new(0));
    let token = Arc::new(());
    let src = Fake {
        count: count.clone(),
        probes: probes.clone(),
        _token: token.clone(),
    };
    let (sampler, rx) = Sampler::spawn(
        SysFs::with_root("/nonexistent"),
        dev(),
        vec![Box::new(src)],
        interval,
    );
    Rig {
        sampler,
        rx,
        count,
        probes,
        token,
    }
}

fn seq_of(s: &Snapshot) -> usize {
    match s.power_w {
        Metric::Value(v) => v as usize,
        Metric::Unavailable(r) => panic!("sahte kaynak sayısal değer üretmeli: {r}"),
    }
}

#[test]
fn rate_changes_and_stop_is_fast() {
    // Uzun aralıkla başla: ilk örnek hemen gelir, ardından örnekleyici 60 sn beklemeye girer.
    let r = rig(Duration::from_secs(60));
    assert_eq!(r.probes.load(Ordering::SeqCst), 1);
    assert_eq!(r.sampler.capabilities().len(), 1);

    let first =
        r.rx.recv_timeout(Duration::from_secs(5))
            .expect("ilk örnek hemen gelmeli");
    assert_eq!(seq_of(&first), 0);

    // Aralığı kısaltmak bekleyen zamanlayıcıyı anında uyandırıp yeni örnekler üretmeli.
    r.sampler.set_interval(Duration::from_millis(5));
    let mut seqs = Vec::new();
    for _ in 0..3 {
        let s =
            r.rx.recv_timeout(Duration::from_secs(5))
                .expect("kısa aralıkta örnek gelmeli");
        seqs.push(seq_of(&s));
    }
    assert!(
        seqs.windows(2).all(|w| w[0] < w[1]),
        "örnek sıra numaraları artan değil: {seqs:?}"
    );
    assert!(seqs[0] >= 1);

    // Uzun aralığa dönüldüğünde stop() bekleme süresini beklemeden hızla kapanmalı.
    r.sampler.set_interval(Duration::from_secs(60));
    let t = Instant::now();
    r.sampler.stop();
    assert!(
        t.elapsed() < Duration::from_secs(5),
        "stop uzun zamanlayıcıyı iptal etmedi: {:?}",
        t.elapsed()
    );
}

#[test]
fn slow_consumer_drops_oldest_keeps_newest() {
    let r = rig(Duration::from_millis(1));
    // Tüketici okumadan önce üreticinin en az 30 örnek üretmesini bekle (sabit sleep yerine sayaç).
    let deadline = Instant::now() + Duration::from_secs(5);
    while r.count.load(Ordering::SeqCst) < 30 {
        assert!(
            Instant::now() < deadline,
            "üretici 30 örneğe ulaşmadı: {}",
            r.count.load(Ordering::SeqCst)
        );
        std::thread::sleep(Duration::from_millis(5));
    }

    // Kuyruk kapasitesi toplamda birkaç örnek (A: 2, B: 2 + iletici: 1); tüketici okumaya
    // başladığında en eski örnekler atılmış olmalı ve birkaç okumada >= 25. örneğe ulaşmalı.
    let mut seqs = Vec::new();
    let mut ats = Vec::new();
    for _ in 0..16 {
        let s =
            r.rx.recv_timeout(Duration::from_secs(5))
                .expect("tüketici snapshot alabilmeli");
        let seq = seq_of(&s);
        seqs.push(seq);
        ats.push(s.at);
        if seq >= 25 {
            break;
        }
    }

    assert!(
        seqs.windows(2).all(|w| w[0] < w[1]),
        "sıra numaraları kesin artan değil: {seqs:?}"
    );
    assert!(
        ats.windows(2).all(|w| w[0] <= w[1]),
        "zaman damgaları monoton değil"
    );
    let last_seq = *seqs.last().expect("en az bir snapshot alınmalı");
    assert!(
        last_seq >= 25,
        "en yeni örneklere ulaşılamadı, son sıra: {last_seq}, görülenler: {seqs:?}"
    );
    assert!(
        seqs.len() < last_seq.saturating_sub(5),
        "eski örnekler atılmadı: {} okumada {} sırasına ulaşıldı ({seqs:?})",
        seqs.len(),
        last_seq
    );
    assert!(r.count.load(Ordering::SeqCst) > seqs.len() + 5);
    r.sampler.stop();
}

#[test]
fn dropping_receiver_shuts_threads_down() {
    let r = rig(Duration::from_millis(10));
    assert!(r.rx.recv_timeout(Duration::from_secs(5)).is_ok());
    let Rig {
        sampler, rx, token, ..
    } = r;
    drop(rx);
    // Kaynak thread'e taşındı; thread çıkınca token serbest kalır.
    let end = Instant::now() + Duration::from_secs(5);
    while Arc::strong_count(&token) > 1 && Instant::now() < end {
        std::thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(Arc::strong_count(&token), 1, "thread kapanmadı");
    let t = Instant::now();
    sampler.stop();
    assert!(t.elapsed() < Duration::from_secs(5));
}

#[test]
fn sample_once_calls_sample_twice() {
    let count = Arc::new(AtomicUsize::new(0));
    let src = Fake {
        count: count.clone(),
        probes: Arc::new(AtomicUsize::new(0)),
        _token: Arc::new(()),
    };
    let mut v: Vec<Box<dyn MetricSource>> = vec![Box::new(src)];
    let s = sample_once(
        &SysFs::with_root("/nonexistent"),
        &dev(),
        &mut v,
        Duration::from_millis(5),
    );
    assert_eq!(count.load(Ordering::SeqCst), 2);
    assert_eq!(s.power_w, Metric::Value(1.0));
}
