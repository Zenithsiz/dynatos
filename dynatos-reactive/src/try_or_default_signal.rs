//! Try or default signal

use {
	crate::{
		SignalBorrow,
		SignalBorrowMut,
		SignalGetClonedDefaultImpl,
		SignalGetDefaultImpl,
		SignalSetDefaultImpl,
		SignalUpdateDefaultImpl,
		SignalWithDefaultImpl,
	},
	core::ops::{Deref, DerefMut, Try},
};

/// Try of default signal
///
/// Wrapper over a signal with a [`Try`] type
#[derive(Clone, Debug)]
pub struct TryOrDefaultSignal<S, O> {
	signal:  S,
	default: O,
}

impl<S, O> TryOrDefaultSignal<S, O> {
	/// Creates a new try signal from a signal using the default value of `O`
	pub fn new(signal: S) -> Self
	where
		O: Default,
	{
		Self::with_default(signal, O::default())
	}

	/// Creates a new try signal from a signal and a default value
	pub const fn with_default(signal: S, default: O) -> Self
	where
		O: Default,
	{
		Self { signal, default }
	}
}

/// Borrow for [`TryOrDefaultSignal`]
pub struct TryOrDefaultSignalBorrow<'a, S: SignalBorrow + 'a, O> {
	borrow:  S::Ref<'a>,
	default: &'a O,
}

impl<'a, S, O, T> Deref for TryOrDefaultSignalBorrow<'a, S, O>
where
	S: SignalBorrow<Ref<'a>: Deref<Target = T>> + 'a,
	T: TryRef<Output = O> + 'a,
{
	type Target = T::Output;

	fn deref(&self) -> &Self::Target {
		match self.borrow.as_output() {
			Some(output) => output,
			None => self.default,
		}
	}
}

impl<S: SignalBorrow, O> SignalBorrow for TryOrDefaultSignal<S, O> {
	type Ref<'a>
		= TryOrDefaultSignalBorrow<'a, S, O>
	where
		Self: 'a;

	fn borrow(&self) -> Self::Ref<'_> {
		TryOrDefaultSignalBorrow {
			borrow:  self.signal.borrow(),
			default: &self.default,
		}
	}
}

/// Mutable borrow for [`TryOrDefaultSignal`]
pub struct TryOrDefaultSignalBorrowMut<'a, S: SignalBorrowMut + 'a, O> {
	borrow:  S::RefMut<'a>,
	default: &'a O,
}

impl<'a, S, O, T> Deref for TryOrDefaultSignalBorrowMut<'a, S, O>
where
	S: SignalBorrowMut<RefMut<'a>: Deref<Target = T>> + 'a,
	T: TryRef<Output = O> + 'a,
{
	type Target = T::Output;

	fn deref(&self) -> &Self::Target {
		match self.borrow.as_output() {
			Some(output) => output,
			None => self.default,
		}
	}
}

impl<'a, S, O, T> DerefMut for TryOrDefaultSignalBorrowMut<'a, S, O>
where
	S: SignalBorrowMut<RefMut<'a>: DerefMut<Target = T>> + 'a,
	T: TryRefMut<Output = O> + 'a,
	O: Clone,
{
	fn deref_mut(&mut self) -> &mut Self::Target {
		self.borrow.get_or_make_mut(|| self.default.clone())
	}
}

impl<S: SignalBorrowMut, O> SignalBorrowMut for TryOrDefaultSignal<S, O> {
	type RefMut<'a>
		= TryOrDefaultSignalBorrowMut<'a, S, O>
	where
		Self: 'a;

	fn borrow_mut(&self) -> Self::RefMut<'_> {
		TryOrDefaultSignalBorrowMut {
			borrow:  self.signal.borrow_mut(),
			default: &self.default,
		}
	}
}


impl<S, O> SignalGetDefaultImpl for TryOrDefaultSignal<S, O> {}
impl<S, O> SignalGetClonedDefaultImpl for TryOrDefaultSignal<S, O> {}
impl<S, O> SignalWithDefaultImpl for TryOrDefaultSignal<S, O> {}

impl<S, O> SignalSetDefaultImpl for TryOrDefaultSignal<S, O> {}
impl<S, O> SignalUpdateDefaultImpl for TryOrDefaultSignal<S, O> {}


/// [`Try`] extension for references
pub trait TryRef: Try {
	/// Gets the output of this try type, if it exists
	fn as_output(&self) -> Option<&Self::Output>;
}

impl<T> TryRef for Option<T> {
	fn as_output(&self) -> Option<&Self::Output> {
		self.as_ref()
	}
}
impl<T, E> TryRef for Result<T, E> {
	fn as_output(&self) -> Option<&Self::Output> {
		self.as_ref().ok()
	}
}


/// [`Try`] extension for mutable references
pub trait TryRefMut: TryRef {
	/// Gets the output of this try type, or modifies it to have
	/// an output with the value `default()` otherwise.
	fn get_or_make_mut(&mut self, default: impl FnOnce() -> Self::Output) -> &mut Self::Output;
}

impl<T> TryRefMut for Option<T> {
	fn get_or_make_mut(&mut self, default: impl FnOnce() -> Self::Output) -> &mut Self::Output {
		self.get_or_insert_with(default)
	}
}

impl<T, E> TryRefMut for Result<T, E> {
	fn get_or_make_mut(&mut self, default: impl FnOnce() -> Self::Output) -> &mut Self::Output {
		match self {
			Self::Ok(output) => output,
			Self::Err(_) => {
				*self = Ok(default());
				self.as_mut().ok().expect("Just assigned")
			},
		}
	}
}

#[cfg(test)]
mod tests {
	use {
		super::*,
		crate::{Signal, SignalGet, SignalSet},
	};

	#[test]
	fn result() {
		let res_signal = Signal::new(Ok::<u32, &'static str>(5));
		let try_signal = TryOrDefaultSignal::<_, u32>::with_default(res_signal.clone(), 1);

		assert_eq!(try_signal.get(), 5);
		res_signal.set(Err("err"));
		assert_eq!(try_signal.get(), 1);
		try_signal.set(7);
		assert_eq!(res_signal.get(), Ok(7));
		assert_eq!(try_signal.get(), 7);
	}
}
