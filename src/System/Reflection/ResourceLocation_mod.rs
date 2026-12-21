use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+ResourceLocation")]
cordl_type! {
    #[il2cpp("System.Reflection", "ResourceLocation")]
    enum ResourceLocation: i32 {
        ContainedInAnotherAssembly = 2i32,
        ContainedInManifestFile = 4i32,
        Embedded = 1i32,
    }
}
