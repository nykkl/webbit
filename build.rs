fn main() {
	#[cfg(feature = "default-stylesheet")]
	{
		use std::{env::var, fs::write, path::Path};

		let css = webbit_style::default_stylesheet().expect("failed to compile webbit's default stylesheet");
		write(Path::new(&var("OUT_DIR").unwrap()).join("webbit-default.css"), css).unwrap();

		// the sass that went into the css above is the only input to this script
		println!("cargo:rerun-if-changed=webbit-style/default.sass");
		println!("cargo:rerun-if-changed=webbit-style/style");
	}
}
