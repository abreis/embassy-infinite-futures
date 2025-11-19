# embassy-infinite-futures

Usage:
```rust
embassy_infinite_futures::generate_select!(2);
```

The macro expand to the following code (example for two futures):

```rust
use core::future::Future;
use core::pin::Pin;
use core::task::{Context, Poll};

/// Result for [`select2`].
#[derive(Debug, Clone)]
pub enum Either2<T1, T2> {
    Future1(T1),
    Future2(T2),
}

/// Same as [`select`], but with 2 futures.
pub fn select2<T1, T2>(f1: T1, f2: T2) -> Select2<T1, T2>
where
    T1: Future,
    T2: Future,
{
    Select2 { fut1, fut2 }
}

/// Future for the [`select2`] function.
#[derive(Debug)]
#[must_use = "futures do nothing unless you `.await` or poll them"]
pub struct Select2<T1, T2> {
    fut1: T1,
    fut2: T2,
}

impl<T1, T2> Future for Select2<T1, T2>
where
    T1: Future,
    T2: Future,
{
    type Output = Either2<T1::Output, T2::Output>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let this = unsafe { self.get_unchecked_mut() };

        let fut1 = unsafe { Pin::new_unchecked(&mut this.fut1) };
        if let Poll::Ready(x) = fut1.poll(cx) {
            return Poll::Ready(Either2::Future1(x));
        }

        let fut2 = unsafe { Pin::new_unchecked(&mut this.fut2) };
        if let Poll::Ready(x) = fut2.poll(cx) {
            return Poll::Ready(Either2::Future2(x));
        }

        Poll::Pending
    }
}
```
