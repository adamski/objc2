//! Test that classes get a random suffix with the `unique-class-names` feature.
#![cfg(feature = "unique-class-names")]
use objc2::runtime::{AnyClass, NSObject};
use objc2::{define_class, ClassType};

fn assert_has_suffix<T: ClassType>() {
    let name = T::class().name().to_str().unwrap();
    let base = T::NAME.to_str().unwrap();
    assert!(name.starts_with(&format!("{base}_")), "{name}");
    assert!(AnyClass::get(T::NAME).is_none());
}

#[test]
fn auto_name() {
    define_class!(
        #[unsafe(super(NSObject))]
        struct AutoName;
    );
    assert_has_suffix::<AutoName>();
}

#[test]
fn explicit_name() {
    define_class!(
        #[unsafe(super(NSObject))]
        #[name = "UniqueClassNamesExplicit"]
        struct Explicit;
    );
    assert_has_suffix::<Explicit>();
}
