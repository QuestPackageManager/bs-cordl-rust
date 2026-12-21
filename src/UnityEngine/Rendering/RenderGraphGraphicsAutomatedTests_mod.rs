use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderGraphGraphicsAutomatedTests")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "RenderGraphGraphicsAutomatedTests", feature = "UnityEngine+Rendering+RenderGraphGraphicsAutomatedTests")]
    class RenderGraphGraphicsAutomatedTests: __il::Il2CppObject {
        methods {
            static fn get_activatedFromCommandLine() -> bool;
            static fn get_enabled() -> bool;
            static fn get_forceRenderGraphState() -> crate::System::Nullable_1<bool>;
            static fn set_enabled(value: bool);
            static fn set_forceRenderGraphState(value: crate::System::Nullable_1<bool>);
        }
    }
}
