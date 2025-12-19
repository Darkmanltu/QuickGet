use std::thread;
pub struct ThreadPool{
    threads : Vec<thread::JoinHandle<()>>,
};

impl ThreadPool {
    // creation of new thread
    //
    pub fn new(size: usize) -> ThreadPool {
        // panic if size is zero
        assert!(size > 0);
        
        let mut threads = Vec::with_capacity(size);
        for _ in 0..size{
            // empty for now
        }
        ThreadPool {threads}

    }

    // attempt at build

    // pub fn build(size: usize) -> Reselt<ThreadPool, PoolCreationError> {
    //    if (size > 0){
    //     Ok<ThreadPool>
    //    }
    //    else {
    //     Err(PoolCreationError)
    //    }
    // }
    pub fn execute<F>(&self, f: F)
    where
        F: FnOnce() + Send + 'static,
    {}
}

