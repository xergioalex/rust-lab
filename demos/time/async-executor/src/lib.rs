//! An async runtime in one page, with a diary of what it does.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Wake, Waker};

/// The outside world: at a given moment, it wakes whoever is waiting.
#[derive(Default)]
struct World {
    now: u32,
    alarms: Vec<(u32, Waker)>,
    diary: Vec<String>,
}

type Shared = Rc<RefCell<World>>;

/// A future that is ready when the clock reaches `until`.
struct Boil {
    world: Shared,
    until: u32,
}

impl Future for Boil {
    type Output = ();

    fn poll(self: Pin<&mut Self>, context: &mut Context) -> Poll<()> {
        let mut world = self.world.borrow_mut();
        if world.now >= self.until {
            return Poll::Ready(());
        }
        world.alarms.push((self.until, context.waker().clone()));
        Poll::Pending
    }
}

/// Reads like ordinary code. Each `await` is a place where it can pause.
async fn cook(dish: &'static str, times: [u32; 2], world: Shared) {
    let say = |what: &str| {
        let mut world = world.borrow_mut();
        let line = format!("{} {dish} {what}", world.now);
        world.diary.push(line);
    };
    for (minutes, step) in times.into_iter().zip(["water", "sauce"]) {
        say(&format!("starts the {step}"));
        let until = world.borrow().now + minutes;
        Boil {
            world: Rc::clone(&world),
            until,
        }
        .await;
    }
    say("is served");
}

/// Waking a task only means: put it in the queue again.
struct Task {
    id: usize,
    queue: Arc<Mutex<VecDeque<usize>>>,
    queued: AtomicBool,
}

impl Wake for Task {
    fn wake(self: Arc<Self>) {
        if !self.queued.swap(true, Ordering::Relaxed) {
            self.queue.lock().unwrap().push_back(self.id);
        }
    }
}

/// Takes "3 2 4 1": minutes of water and sauce for the pasta, then the rice.
/// Answers "minute who what" for each event.
pub fn kitchen(input: &str) -> String {
    let minutes: Vec<u32> = input
        .split(' ')
        .flat_map(str::parse)
        .map(|m: u32| m.min(20))
        .collect();
    let [a, b, c, d] = minutes[..] else {
        return "I need four times".to_string();
    };
    let world = Shared::default();
    let queue = Arc::new(Mutex::new(VecDeque::from([0, 1])));
    let mut futures: Vec<Option<Pin<Box<dyn Future<Output = ()>>>>> = vec![
        Some(Box::pin(cook("pasta", [a, b], Rc::clone(&world)))),
        Some(Box::pin(cook("rice", [c, d], Rc::clone(&world)))),
    ];
    let tasks: Vec<Arc<Task>> = (0..2)
        .map(|id| {
            Arc::new(Task {
                id,
                queue: Arc::clone(&queue),
                queued: true.into(),
            })
        })
        .collect();

    loop {
        let next = queue.lock().unwrap().pop_front();
        if let Some(id) = next {
            tasks[id].queued.store(false, Ordering::Relaxed);
            let Some(future) = &mut futures[id] else {
                continue;
            };
            let waker = Waker::from(Arc::clone(&tasks[id]));
            let name = ["pasta", "rice"][id];
            let note = |what: &str| {
                let mut world = world.borrow_mut();
                let line = format!("{} cook {what} {name}", world.now);
                world.diary.push(line);
            };
            note("looks at");
            if future
                .as_mut()
                .poll(&mut Context::from_waker(&waker))
                .is_ready()
            {
                futures[id] = None;
            } else {
                note("leaves");
            }
        } else {
            // Nobody is ready: jump to the next alarm instead of going around.
            let mut world = world.borrow_mut();
            let Some(next) = world.alarms.iter().map(|(at, _)| *at).min() else {
                break;
            };
            world.now = next;
            let (ring, later) = std::mem::take(&mut world.alarms)
                .into_iter()
                .partition(|(at, _)| *at <= next);
            world.alarms = later;
            for (_, waker) in ring {
                waker.wake();
            }
        }
    }
    let diary = &world.borrow().diary;
    diary.join("\n")
}

labkit::text_demo!(kitchen);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn waiting_happens_at_the_same_time() {
        let diary = kitchen("3 2 4 1");
        // One after the other would take 10 minutes.
        assert!(diary.contains("5 pasta is served"));
        assert!(diary.contains("5 rice is served"));
    }

    #[test]
    fn the_cook_never_looks_without_a_reason() {
        // One look to begin, and one for each of the two alarms.
        assert_eq!(kitchen("3 2 4 1").matches("looks at pasta").count(), 3);
    }

    #[test]
    fn with_nothing_to_wait_for_it_never_pauses() {
        assert!(!kitchen("0 0 0 0").contains("leaves"));
    }
}
