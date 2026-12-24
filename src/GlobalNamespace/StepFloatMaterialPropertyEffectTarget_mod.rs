use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_StepFloatMaterialPropertyEffectTarget")]
cordl_type! {
    #[il2cpp("", "StepFloatMaterialPropertyEffectTarget", feature = "StepFloatMaterialPropertyEffectTarget")]
    class StepFloatMaterialPropertyEffectTarget: crate::GlobalNamespace::FloatFxGroupEffectTarget, marker = UnityObject {
        fields {
            pub _materialPropertyBlockController: __il::Gc<crate::GlobalNamespace::MaterialPropertyBlockController>,
            pub _propertyName: __il::Gc<__il::Il2CppString>,
            pub _stepFactor: f32,
            pub _stepSize: f32,
            pub _propertyId: i32,
        }
        methods {
            inst fn Awake();
            ctor fn New();
            inst fn SetFloat(value: f32);
            virtual(4) fn SetValue(groupId: i32, elementId: i32, value: f32);
            virtual(5) fn TriggerValue(groupId: i32, elementId: i32, value: f32);
            inst fn _ctor() = ".ctor";
        }
    }
}
