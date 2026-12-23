//! GPU load from the `GPU Engine` performance counters, which Task Manager shows too.

use std::collections::HashMap;
use std::ptr::{null, null_mut};

use windows_sys::Win32::System::Performance::{
    PDH_CSTATUS_NEW_DATA, PDH_CSTATUS_VALID_DATA, PDH_FMT_COUNTERVALUE_ITEM_W, PDH_FMT_DOUBLE,
    PDH_HCOUNTER, PDH_HQUERY, PDH_MORE_DATA, PdhAddEnglishCounterW, PdhCloseQuery,
    PdhCollectQueryData, PdhGetFormattedCounterArrayW, PdhOpenQueryW,
};
use windows_sys::core::PWSTR;

/// One value for each process and 3D engine.
const COUNTER: &str = r"\GPU Engine(*engtype_3D)\Utilization Percentage";

/// Stays on the thread that opened it.
pub struct GpuQuery {
    query: PDH_HQUERY,
    counter: PDH_HCOUNTER,
}

impl GpuQuery {
    /// `None` without a GPU driver that has the counters.
    pub fn open() -> Option<Self> {
        let mut query = null_mut();
        // SAFETY: a null source means live data; `query` is live and writable.
        if unsafe { PdhOpenQueryW(null(), 0, &mut query) } != 0 {
            return None;
        }
        // From here on dropping it closes the query.
        let mut this = Self {
            query,
            counter: null_mut(),
        };
        let path: Vec<u16> = COUNTER.encode_utf16().chain([0]).collect();
        // SAFETY: the query is open, `path` ends with a zero and the counter is writable.
        let added = unsafe { PdhAddEnglishCounterW(query, path.as_ptr(), 0, &mut this.counter) };
        // A rate needs two collections; this is the first.
        // SAFETY: the query is open.
        (added == 0 && unsafe { PdhCollectQueryData(query) } == 0).then_some(this)
    }

    /// The load of the busiest 3D engine since the read before, in percent.
    pub fn read(&mut self) -> Option<u8> {
        // SAFETY: the query is open.
        if unsafe { PdhCollectQueryData(self.query) } != 0 {
            return None;
        }
        let (mut bytes, mut count) = (0, 0);
        // SAFETY: with a size of zero nothing is written but the size and the count.
        let status = unsafe {
            PdhGetFormattedCounterArrayW(
                self.counter,
                PDH_FMT_DOUBLE,
                &mut bytes,
                &mut count,
                null_mut(),
            )
        };
        if status != PDH_MORE_DATA {
            return None;
        }
        // The items come first and their names after them, all within `bytes`.
        let item = size_of::<PDH_FMT_COUNTERVALUE_ITEM_W>();
        let mut items: Vec<PDH_FMT_COUNTERVALUE_ITEM_W> =
            Vec::with_capacity((bytes as usize).div_ceil(item));
        // SAFETY: the buffer is aligned for the items and at least `bytes` long. On success the
        // first `count` items are written, and they fit into `bytes`.
        unsafe {
            let status = PdhGetFormattedCounterArrayW(
                self.counter,
                PDH_FMT_DOUBLE,
                &mut bytes,
                &mut count,
                items.as_mut_ptr(),
            );
            if status != 0 {
                return None;
            }
            items.set_len(count as usize);
        }
        let mut engines: HashMap<String, f64> = HashMap::new();
        for item in &items {
            let status = item.FmtValue.CStatus;
            if status != PDH_CSTATUS_VALID_DATA && status != PDH_CSTATUS_NEW_DATA {
                continue;
            }
            // SAFETY: the name points into the buffer of `items`, which is still alive, and
            // ends with a zero. The value was asked for as a double.
            let (name, load) = unsafe { (text(item.szName), item.FmtValue.Anonymous.doubleValue) };
            *engines.entry(engine(&name).to_owned()).or_default() += load;
        }
        let busiest = engines.into_values().max_by(f64::total_cmp)?;
        Some(busiest.round().clamp(0.0, 100.0) as u8)
    }
}

impl Drop for GpuQuery {
    fn drop(&mut self) {
        // SAFETY: the query is open and nothing uses it after this.
        unsafe { PdhCloseQuery(self.query) };
    }
}

/// `pid_4_luid_0x0_0x1_phys_0_eng_0_engtype_3D` without its process.
fn engine(instance: &str) -> &str {
    instance
        .find("luid_")
        .map_or(instance, |at| &instance[at..])
}

/// # Safety
/// `at` is null or points to text that ends with a zero.
unsafe fn text(at: PWSTR) -> String {
    if at.is_null() {
        return String::new();
    }
    // SAFETY: every unit up to and including the zero can be read, as the caller says.
    let units = unsafe {
        let length = (0..).take_while(|&i| *at.add(i) != 0).count();
        std::slice::from_raw_parts(at, length)
    };
    String::from_utf16_lossy(units)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn processes_of_one_engine_are_counted_together() {
        let name = "pid_4_luid_0x0_0x1_phys_0_eng_0_engtype_3D";
        assert_eq!(engine(name), "luid_0x0_0x1_phys_0_eng_0_engtype_3D");
        assert_eq!(engine("odd"), "odd");
    }
}
