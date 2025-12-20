use std::{
    sync::{Arc, Mutex, mpsc}, 
    thread};
pub struct ThreadPool{
    workers : Vec<Worker>,
    sender : Option<mpsc::Sender<Job>>,
}

type Job = Box<dyn FnOnce() + Send + 'static> ;

impl ThreadPool {
    // creation of new thread
    //
    pub fn new(size: usize) -> ThreadPool {
        // panic if size is zero
        assert!(size > 0);
        
        let (sender, receiver) = mpsc::channel();

        let receiver = Arc::new(Mutex::new(receiver));


        let mut workers = Vec::with_capacity(size);

        for id in 0..size {
            workers.push(Worker::new(id, Arc::clone(&receiver)));
        }

        ThreadPool { workers, sender: Some(sender) }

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
    {
        let job = Box::new(f);

        self.sender.as_ref().unwrap().send(job).unwrap();
    }
}
struct Worker{
    id: usize,
    thread: thread::JoinHandle<()>,
}

impl Worker {
    fn new (id: usize, receiver: Arc<Mutex<mpsc::Receiver<Job>>>) -> Worker{
        let thread = thread::spawn(move || {
            loop {
                let job = receiver.lock().unwrap().recv().unwrap();

                println!("Worker {id} got a job; executing.");

                job();
            }
        });

        Worker { id, thread }
    }
}

impl Drop for ThreadPool {

    fn drop (&mut self){
        drop(self.workers.take());

        for worker in  self.workers.drain(..) {
            println!("Shutting dwn a worker thread {}". worker.id);

            worker.thread.join().unwrap();
        }
    }
}