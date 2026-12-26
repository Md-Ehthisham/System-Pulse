use std::time::Instant;
use windows_sys::Wdk::Graphics::Direct3D::*;
pub struct Gpu {
    adapter: D3DKMT_ADAPTERINFO,
    prev: Vec<i64>,
    time: Instant,
}
impl Drop for Gpu {
    fn drop(&mut self) {
        unsafe {
            D3DKMTCloseAdapter(&D3DKMT_CLOSEADAPTER {
                hAdapter: self.adapter.hAdapter,
            });
        }
    }
}
impl Gpu {
    fn info<T: Default>(&self, kind: i32) -> Option<T> {
        let mut data = T::default();
        let mut q = D3DKMT_QUERYADAPTERINFO {
            hAdapter: self.adapter.hAdapter,
            Type: kind,
            pPrivateDriverData: std::ptr::from_mut(&mut data).cast(),
            PrivateDriverDataSize: std::mem::size_of::<T>() as u32,
        };
        (unsafe { D3DKMTQueryAdapterInfo(&mut q) } == 0).then_some(data)
    }
    pub fn open() -> Option<Self> {
        unsafe {
            let mut entries = [D3DKMT_ADAPTERINFO::default(); 16];
            let mut e = D3DKMT_ENUMADAPTERS2 {
                NumAdapters: 16,
                pAdapters: entries.as_mut_ptr(),
            };
            if D3DKMTEnumAdapters2(&raw mut e) != 0 {
                return None;
            }
            let mut chosen = None;
            for adapter in entries.into_iter().take(e.NumAdapters as usize) {
                let mut gpu = Self {
                    adapter,
                    prev: vec![],
                    time: Instant::now(),
                };
                if chosen.is_some()
                    || gpu
                        .info::<D3DKMT_QUERY_DEVICE_IDS>(KMTQAITYPE_PHYSICALADAPTERDEVICEIDS)
                        .is_none_or(|ids| ids.DeviceIds.VendorID != 0x10de)
                {
                    continue;
                }
                let mut q = D3DKMT_QUERYSTATISTICS {
                    Type: D3DKMT_QUERYSTATISTICS_ADAPTER,
                    AdapterLuid: adapter.AdapterLuid,
                    ..Default::default()
                };
                if D3DKMTQueryStatistics(&raw mut q) != 0 {
                    continue;
                }
                let count = q.QueryResult.AdapterInformation.NodeCount;
                if (1..=128).contains(&count) {
                    gpu.prev.resize(count as usize, 0);
                    // The first read only establishes the baseline counters.
                    if gpu.read().0.is_some() {
                        chosen = Some(gpu)
                    }
                }
            }
            chosen
        }
    }
    // Returns (usage %, temperature °C). Each part fails on its own, so a missing
    // temperature no longer hides a valid usage reading.
    pub fn read(&mut self) -> (Option<f32>, Option<f32>) {
        let temp = self.temperature();
        (self.load(), temp)
    }
    fn temperature(&self) -> Option<f32> {
        let temp = self
            .info::<D3DKMT_ADAPTER_PERFDATA>(KMTQAITYPE_ADAPTERPERFDATA)?
            .Temperature;
        (10..=1250).contains(&temp).then(|| temp as f32 / 10.)
    }
    // Usage is the busiest WDDM engine node over the interval since the last successful read.
    // Counters are committed only when every node was read, so a failed query cannot leave
    // the baselines half-updated and produce a false spike on the next reading.
    fn load(&mut self) -> Option<f32> {
        unsafe {
            let mut counters = [0i64; 128];
            let now = &mut counters[..self.prev.len()];
            for i in 0..self.prev.len() {
                let mut q = D3DKMT_QUERYSTATISTICS {
                    Type: D3DKMT_QUERYSTATISTICS_NODE,
                    AdapterLuid: self.adapter.AdapterLuid,
                    ..Default::default()
                };
                q.Anonymous.QueryNode.NodeId = i as u32;
                if D3DKMTQueryStatistics(&raw mut q) != 0 {
                    return None;
                }
                now[i] = q.QueryResult.NodeInformation.GlobalInformation.RunningTime;
            }
            // Sample the clock after the counters so the interval matches the counter snapshot.
            let t = Instant::now();
            let busy: i64 = now
                .iter()
                .zip(&self.prev)
                .map(|(n, p)| n.saturating_sub(*p))
                .max()
                .unwrap_or(0);
            let elapsed = (t - self.time).as_secs_f64().max(0.001);
            self.prev.copy_from_slice(now);
            self.time = t;
            // WDDM engine runtime counters are in 100 ns ticks.
            Some((busy.max(0) as f64 / 100_000. / elapsed).min(100.) as f32)
        }
    }
}
