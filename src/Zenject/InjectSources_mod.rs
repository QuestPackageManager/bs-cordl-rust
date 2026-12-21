use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+InjectSources")]
cordl_type! {
    #[il2cpp("Zenject", "InjectSources")]
    enum InjectSources: i32 {
        Any = 0i32,
        AnyParent = 3i32,
        Local = 1i32,
        Parent = 2i32,
    }
}
