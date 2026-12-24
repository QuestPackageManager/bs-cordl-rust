use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_CombineGroupIdToVector4FloatFxGroupEffectTarget")]
cordl_type! {
    #[il2cpp("", "CombineGroupIdToVector4FloatFxGroupEffectTarget", feature = "CombineGroupIdToVector4FloatFxGroupEffectTarget")]
    class CombineGroupIdToVector4FloatFxGroupEffectTarget: crate::GlobalNamespace::FloatFxGroupEffectTarget, marker = UnityObject {
        fields {
            pub _propertyName: __il::Gc<__il::Il2CppString>,
            pub _materialPropertyBlockController: __il::Gc<crate::GlobalNamespace::MaterialPropertyBlockController>,
            pub _defaultValue: crate::UnityEngine::Vector4,
            pub _lightGroupsToIndices: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::CombineGroupIdToVector4FloatFxGroupEffectTarget_LightGroupSOToIndex>>,
            pub _beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>,
            pub _didReceiveEventThisFrame: bool,
            pub _groupIdToIndex: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, i32>>,
            pub _propertyId: i32,
            pub _data: crate::UnityEngine::Vector4,
        }
        types {
            #[cfg(feature = "CombineGroupIdToVector4FloatFxGroupEffectTarget+LightGroupSOToIndex")]
            pub LightGroupSOToIndex = crate::GlobalNamespace::CombineGroupIdToVector4FloatFxGroupEffectTarget_LightGroupSOToIndex;
        }
        methods {
            inst fn ApplyDataIfReceived();
            inst fn Awake();
            inst fn HandleBeatmapCallbacksControllerDidProcessAllCallbacksThisFrame();
            ctor fn New();
            inst fn OnDestroy();
            virtual(4) fn SetValue(groupId: i32, elementId: i32, value: f32);
            inst fn Start();
            virtual(5) fn TriggerValue(groupId: i32, elementId: i32, value: f32);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_CombineGroupIdToVector4FloatFxGroupEffectTarget+LightGroupSOToIndex")]
cordl_type! {
    #[il2cpp("", "CombineGroupIdToVector4FloatFxGroupEffectTarget/LightGroupSOToIndex", feature = "CombineGroupIdToVector4FloatFxGroupEffectTarget+LightGroupSOToIndex")]
    struct CombineGroupIdToVector4FloatFxGroupEffectTarget_LightGroupSOToIndex {
        fields {
            pub lightGroup: __il::Gc<crate::GlobalNamespace::LightGroupSO>,
            pub index: i32,
        }
    }
}
