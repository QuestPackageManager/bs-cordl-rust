use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StartDragArgs")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StartDragArgs", feature = "UnityEngine+UIElements+StartDragArgs")]
    struct StartDragArgs {
        fields {
            pub _title_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _visualMode_k__BackingField: crate::UnityEngine::UIElements::DragVisualMode,
            pub _genericData_k__BackingField: __il::Gc<crate::System::Collections::Hashtable>,
            pub _unityObjectReferences_k__BackingField: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::Object>>>,
            pub _assetPaths_k__BackingField: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
        }
        methods {
            inst fn SetGenericData(key: __il::Gc<__il::Il2CppString>, data: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor(title: __il::Gc<__il::Il2CppString>, visualMode: crate::UnityEngine::UIElements::DragVisualMode) = ".ctor";
            inst fn get_assetPaths() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn get_genericData() -> __il::Gc<crate::System::Collections::Hashtable>;
            inst fn get_title() -> __il::Gc<__il::Il2CppString>;
            inst fn get_unityObjectReferences() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::Object>>>;
            inst fn get_visualMode() -> crate::UnityEngine::UIElements::DragVisualMode;
            inst fn set_assetPaths(value: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>);
            inst fn set_genericData(value: __il::Gc<crate::System::Collections::Hashtable>);
            inst fn set_unityObjectReferences(value: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::Object>>>);
        }
    }
}
