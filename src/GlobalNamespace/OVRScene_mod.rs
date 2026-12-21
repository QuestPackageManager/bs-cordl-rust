use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRScene")]
cordl_type! {
    #[il2cpp("", "OVRScene", feature = "OVRScene")]
    class OVRScene: __il::Il2CppObject {
        methods {
            static fn RequestSpaceSetup_1() -> crate::GlobalNamespace::OVRTask_1<bool> = "RequestSpaceSetup";
            static fn RequestSpaceSetup_IReadOnlyList_1_2(classifications: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<crate::GlobalNamespace::OVRSemanticLabels_Classification>>) -> crate::GlobalNamespace::OVRTask_1<bool> = "RequestSpaceSetup";
            static fn RequestSpaceSetup_Il2CppString0(labels: __il::Gc<__il::Il2CppString>) -> crate::GlobalNamespace::OVRTask_1<bool> = "RequestSpaceSetup";
            static fn ValidateRequestString(labels: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>, paramName: __il::Gc<__il::Il2CppString>);
        }
    }
}
