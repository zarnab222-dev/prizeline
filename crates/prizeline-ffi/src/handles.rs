//! Opaque tokens are never dereferenced. Independent handles run concurrently.
//! Removing an entry prevents new calls; taking its value waits for current calls.
use super::{Error, Pool, Result, Search, invalid};
use prizeline_env::CardCatalog;
use std::{
    collections::HashMap,
    ffi::c_void,
    ptr,
    sync::{
        Arc, LazyLock, Mutex,
        atomic::{AtomicUsize, Ordering},
    },
};
type Entry<T> = Arc<Mutex<Option<T>>>;
pub(crate) struct Handles<T>(Mutex<HashMap<usize, Entry<T>>>);
impl<T> Handles<T> {
    fn new() -> Self {
        Self(Mutex::new(HashMap::new()))
    }
    pub fn insert(&self, value: T) -> Result<*mut c_void> {
        static NEXT: AtomicUsize = AtomicUsize::new(1);
        let k = NEXT
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |k| k.checked_add(1))
            .map_err(|_| invalid("handle space exhausted"))?;
        self.0
            .lock()
            .map_err(|_| Error::Panic)?
            .insert(k, Arc::new(Mutex::new(Some(value))));
        Ok(ptr::without_provenance_mut(k))
    }
    pub fn with<R>(&self, p: *mut c_void, f: impl FnOnce(&mut T) -> Result<R>) -> Result<R> {
        let entry = self
            .0
            .lock()
            .map_err(|_| Error::Panic)?
            .get(&p.addr())
            .cloned()
            .ok_or(invalid("invalid handle"))?;
        let mut value = entry.lock().map_err(|_| Error::Panic)?;
        f(value.as_mut().ok_or(invalid("destroyed handle"))?)
    }
    pub fn destroy(&self, p: *mut c_void) -> Result<()> {
        let entry = self
            .0
            .lock()
            .map_err(|_| Error::Panic)?
            .remove(&p.addr())
            .ok_or(invalid("invalid handle"))?;
        drop(entry.lock().unwrap_or_else(|e| e.into_inner()).take());
        Ok(())
    }
}
pub(crate) static REG: LazyLock<Handles<CardCatalog>> = LazyLock::new(Handles::new);
pub(crate) static POOLS: LazyLock<Handles<Pool>> = LazyLock::new(Handles::new);
pub(crate) static SEARCH: LazyLock<Handles<Search>> = LazyLock::new(Handles::new);
