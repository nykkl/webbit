use std::{
	cell::{BorrowError, BorrowMutError, RefCell},
	ops::Deref,
};

pub mod common;
pub mod components;
pub mod elements;
pub mod errors;
pub mod events;
pub mod io;

mod component;
pub use component::*;

mod dynamic_component;
pub use dynamic_component::*;

mod component_content;
pub use component_content::*;

mod context;
pub use context::*;

/// A style element holding the css that the calling crate's build script wrote to `OUT_DIR`
/// as [name].
///
/// (Use [on()](crate::elements::on) to mount.)
///
/// You can use `webbit-style` as a build dependency to build a stylesheet using sass and
/// webbit's predefined mixins, components, etc.
/// Have a look at `webbit_style::StylesheetBuilder`.
///
/// # Example
/// ```rust,ignore
/// on(&root, stylesheet!("app.css"));
/// ```
///
/// # Returns
/// A new, unmounted, style element.
#[macro_export]
macro_rules! stylesheet {
	($name:literal) => {
		$crate::elements::style(include_str!(concat!(env!("OUT_DIR"), "/", $name)))
	};
}

/// The css for the components webbit ships, compiled from webbit's own sass at build time.
///
/// Webbit's components set their css classes themselves, so they only look right if this css (or
/// an app stylesheet that `@use`s `webbit/components` in its place) is present in the document.
/// Mount it with [`elements::style()`](crate::elements::style).
///
/// This is the batteries-included path. An app that wants to configure the styles instead should
/// build its own stylesheet with `webbit-style` and mount that using [`stylesheet!`] -- it can set
/// the sass variables webbit's components expose, and does not need this feature.
///
/// # Example
/// ```rust,ignore
/// on(&root, style(webbit::default_stylesheet()));
/// ```
///
/// # Returns
/// The compiled css.
#[cfg(feature = "default-stylesheet")]
pub fn default_stylesheet() -> &'static str {
	include_str!(concat!(env!("OUT_DIR"), "/webbit-default.css"))
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::errors::{StringErrorHandler, TracksEnvironment};

	#[test]
	fn test() -> Result<(), ()> {
		let (handler, errors) = StringErrorHandler::new("Workspace".to_owned());

		let context = Context::make(7, handler);
		let context = context.clone_for("SelectionFrame");
		let context = context.clone_for("ContextMenu");
		let context = context.clone_for("/click");

		if let Some(mut x) = context.access_mut() {
			if let Some(y) = context.access() {
				*x += *y;
			}
		}

		let errors = errors.get();
		if errors.len() == 1 {
			println!("{}", errors[0]);
			return Ok(());
		}
		Err(())
	}
}
