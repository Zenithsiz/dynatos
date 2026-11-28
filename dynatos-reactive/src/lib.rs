//! Reactivity for `dynatos`

#![feature(
	unsize,
	coerce_unsized,
	unboxed_closures,
	thread_local,
	trait_alias,
	decl_macro,
	auto_traits,
	negative_impls,
	stmt_expr_attributes,
	proc_macro_hygiene,
	macro_metavar_expr,
	try_trait_v2,
	try_trait_v2_residual,
	arbitrary_self_types,
	coverage_attribute,
	share_trait
)]
#![cfg_attr(test, feature(hash_map_macro))]

pub mod async_signal;
pub mod dep_graph;
pub mod derived;
pub mod effect;
pub mod effect_stack;
pub mod enum_split;
mod loc;
pub mod mapped_signal;
pub mod memo;
pub mod run_queue;
pub mod signal;
pub mod split;
pub mod trigger;
pub mod try_or_default_signal;
pub mod with_default;
pub mod world;

pub use self::{
	async_signal::AsyncSignal,
	derived::Derived,
	effect::{Effect, EffectRun, EffectRunCtx, WeakEffect, effect_run_impl_inner},
	enum_split::{EnumSplitSignal, SignalEnumSplit},
	mapped_signal::{MappedSignal, SignalMapped, TryMappedSignal},
	memo::Memo,
	signal::{
		Signal,
		SignalBorrow,
		SignalBorrowMut,
		SignalGet,
		SignalGetClone,
		SignalGetCloned,
		SignalGetClonedDefaultImpl,
		SignalGetCopy,
		SignalGetDefaultImpl,
		SignalReplace,
		SignalSet,
		SignalSetDefaultImpl,
		SignalSetWith,
		SignalUpdate,
		SignalUpdateDefaultImpl,
		SignalWith,
		SignalWithDefaultImpl,
	},
	split::SplitSignal,
	trigger::{Trigger, WeakTrigger},
	try_or_default_signal::TryOrDefaultSignal,
	with_default::{SignalWithDefault, WithDefault},
	world::{GLOBAL_WORLD, GlobalWorld, THREAD_WORLD},
};
