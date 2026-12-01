//! How fresh the birthplace data is: the most recent source date in the loaded
//! dataset's header, shown in the footer.
//!
//! The adapter's `BirthPlaces` serves the repository but not the dataset's
//! header, so the header is read from the dataset file through the core's
//! `BirthPlaceDataset`. The parsed date is cached against the file's
//! modification time and length, so a request costs a `stat`, and a dataset
//! replaced by `codice-fiscale:update-places` is noticed.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::time::SystemTime;

use codicefiscale::BirthPlaceDataset;
use laravel::time::civil::Date;

type Stamp = (SystemTime, u64);
type Cache = HashMap<PathBuf, (Stamp, Option<Date>)>;

static CACHE: Mutex<Option<Cache>> = Mutex::new(None);

/// The most recent source date of the dataset file at `path`; `None` when
/// there is no file, it cannot be loaded or its header lists no source.
pub fn latest_source_date(path: &Path) -> Option<Date> {
    let metadata = std::fs::metadata(path).ok()?;
    let stamp = (metadata.modified().ok()?, metadata.len());

    let mut cache = CACHE.lock().unwrap_or_else(PoisonError::into_inner);
    let cache = cache.get_or_insert_with(HashMap::new);
    if let Some((seen, date)) = cache.get(path)
        && *seen == stamp
    {
        return *date;
    }

    let date = BirthPlaceDataset::load(path)
        .ok()
        .and_then(|dataset| dataset.header().sources.values().max().copied());
    cache.insert(path.to_owned(), (stamp, date));
    date
}
