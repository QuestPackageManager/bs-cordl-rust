use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRScenePrefabOverride")]
cordl_type! {
    #[il2cpp("", "OVRScenePrefabOverride", feature = "OVRScenePrefabOverride")]
    class OVRScenePrefabOverride: __il::Il2CppObject {
        implements {
            crate::UnityEngine::ISerializationCallbackReceiver,
        }
        fields {
            pub Prefab: __il::Gc<crate::GlobalNamespace::OVRSceneAnchor>,
            pub ClassificationLabel: __il::Gc<__il::Il2CppString>,
            pub _editorClassificationIndex: i32,
        }
        methods {
            ctor fn New();
            inst fn UnityEngine_ISerializationCallbackReceiver_OnAfterDeserialize() = "UnityEngine.ISerializationCallbackReceiver.OnAfterDeserialize";
            inst fn UnityEngine_ISerializationCallbackReceiver_OnBeforeSerialize() = "UnityEngine.ISerializationCallbackReceiver.OnBeforeSerialize";
            inst fn UpdateEditorClassificationIndex();
            static fn _UpdateEditorClassificationIndex_g__IndexOf_5_0(label: __il::Gc<__il::Il2CppString>, collection: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>) -> i32 = "<UpdateEditorClassificationIndex>g__IndexOf|5_0";
            inst fn _ctor() = ".ctor";
        }
    }
}
