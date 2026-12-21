use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+NativeRenderPassCompiler+Name"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule.NativeRenderPassCompiler", "Name", feature = "UnityEngine+Rendering+RenderGraphModule+NativeRenderPassCompiler+Name")]
    struct Name {
        fields {
            pub name: __il::Gc<__il::Il2CppString>,
            pub utf8ByteCount: i32,
        }
        methods {
            inst fn _ctor(name: __il::Gc<__il::Il2CppString>, computeUTF8ByteCount: bool) = ".ctor";
        }
    }
}
