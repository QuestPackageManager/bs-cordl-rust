use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRSemanticClassification")]
cordl_type! {
    #[il2cpp("", "OVRSemanticClassification", feature = "OVRSemanticClassification")]
    class OVRSemanticClassification: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::GlobalNamespace::IOVRSceneComponent,
        }
        fields {
            pub _labels: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>,
        }
        consts {
            LabelSeparator: __il::Il2CppChar = __il::Il2CppChar(',' as u16);
        }
        methods {
            inst fn Awake();
            inst fn Contains(label: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn IOVRSceneComponent_Initialize() = "IOVRSceneComponent.Initialize";
            ctor fn New();
            static fn ValidateAndUpgradeLabels(labels: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
            inst fn get_Labels() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<__il::Il2CppString>>>;
        }
    }
}
