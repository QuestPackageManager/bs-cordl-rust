use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+NativeRenderPassCompiler+CompilerContextData+NativePassIterator"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule.NativeRenderPassCompiler", "CompilerContextData/NativePassIterator", feature = "UnityEngine+Rendering+RenderGraphModule+NativeRenderPassCompiler+CompilerContextData+NativePassIterator")]
    struct CompilerContextData_NativePassIterator {
        fields {
            pub m_Ctx: __il::Gc<__il::Il2CppObject>,
            pub m_Index: i32,
        }
        methods {
            inst fn GetEnumerator() -> crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::CompilerContextData_NativePassIterator;
            inst fn MoveNext() -> bool;
            inst fn _ctor(ctx: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn get_Current() -> crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::NativePassData as __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::NativePassData>;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+NativeRenderPassCompiler+CompilerContextData+PassIterator"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule.NativeRenderPassCompiler", "CompilerContextData/PassIterator", feature = "UnityEngine+Rendering+RenderGraphModule+NativeRenderPassCompiler+CompilerContextData+PassIterator")]
    struct CompilerContextData_PassIterator {
        fields {
            pub m_Ctx: __il::Gc<__il::Il2CppObject>,
            pub m_Index: i32,
        }
        methods {
            inst fn GetEnumerator() -> crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::CompilerContextData_PassIterator;
            inst fn MoveNext() -> bool;
            inst fn _ctor(ctx: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn get_Current() -> crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::PassData as __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::PassData>;
        }
    }
}
