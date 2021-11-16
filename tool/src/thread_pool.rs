use futures::executor;
use futures::future::RemoteHandle;
use futures::task::SpawnExt;
use std::cmp;
use std::future::Future;

#[derive(Clone, Debug)]
pub(crate) struct ThreadPool {
    pool: executor::ThreadPool,
    num_threads: usize,
}

impl ThreadPool {
    pub fn new(size: usize) -> Self {
        let num_threads = cmp::max(1, size);
        let pool = executor::ThreadPool::builder()
            .name_prefix("pool-")
            .pool_size(num_threads)
            .create()
            .unwrap();
        Self { pool, num_threads }
    }

    pub fn num_threads(&self) -> usize {
        self.num_threads
    }

    pub fn spawn<Fut>(&self, future: Fut) -> RemoteHandle<<Fut as Future>::Output>
    where
        Fut: Future + Send + 'static,
        <Fut as Future>::Output: Send,
    {
        self.pool.spawn_with_handle(future).unwrap()
    }
}
