use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IRenderingParamsApplicator")]
cordl_type! {
    #[il2cpp("", "IRenderingParamsApplicator", feature = "IRenderingParamsApplicator")]
    interface IRenderingParamsApplicator, contract = IRenderingParamsApplicator_Methods {
        methods {
            virtual(0) fn Apply(sceneType: crate::GlobalNamespace::SceneType, optionalEnvironmentSerializedName: __il::Gc<__il::Il2CppString>);
        }
    }
}
