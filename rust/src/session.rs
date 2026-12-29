use crate::store::{self, Store};
use crate::{aliases, days, item, journal, split};
use chrono::{NaiveDateTime, NaiveTime};
use std::env;

fn pinned_now() -> Option<NaiveDateTime> {
    let moment = env::var("ARIADNE_NOW").ok().and_then(|text| journal::parse_moment(&text));
    let noon = NaiveTime::from_hms_opt(12, 0, 0).unwrap_or(NaiveTime::MIN);
    let day = || env::var("ARIADNE_TODAY").ok().and_then(|text| item::parse_day(&text)).map(|day| day.and_time(noon));
    moment.or_else(day)
}

pub fn now() -> NaiveDateTime {
    pinned_now().unwrap_or_else(|| chrono::Local::now().naive_local())
}

// the helper and the timeline's window read the same folder under the same settings
pub fn opened() -> Result<Store, String> {
    let starts = days::offset(&env::var("day_starts").unwrap_or_default());
    let dir = store::data_dir();
    if let Some(message) = store::stranded(&dir) {
        return Err(message);
    }
    let mut store = Store::open(dir, now(), starts)?;
    store.aliases = aliases::parse(&env::var("tag_aliases").unwrap_or_default());
    store.work = split::work_areas(&env::var("work_areas").unwrap_or_default(), &store.aliases);
    Ok(store)
}
