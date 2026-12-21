use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+NativeRenderPassCompiler+NativeListExtensions"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule.NativeRenderPassCompiler", "NativeListExtensions", feature = "UnityEngine+Rendering+RenderGraphModule+NativeRenderPassCompiler+NativeListExtensions")]
    class NativeListExtensions: __il::Il2CppObject {
        methods {
            static fn LastIndex<T>(list: __il::ByRefMut<crate::Unity::Collections::NativeList_1<T>>) -> i32;
            static fn MakeReadOnlySpan<T>(list: __il::ByRefMut<crate::Unity::Collections::NativeList_1<T>>, first: i32, numElements: i32) -> crate::System::ReadOnlySpan_1<T>;
        }
    }
}
