use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_FloatSDFPointScaleEffect")]
cordl_type! {
    #[il2cpp("", "FloatSDFPointScaleEffect", feature = "FloatSDFPointScaleEffect")]
    class FloatSDFPointScaleEffect: crate::GlobalNamespace::FloatFxGroupEffectTarget, marker = UnityObject {
        fields {
            pub _colorPoints: __il::Gc<crate::GlobalNamespace::SDFPoint>,
            pub _valueBounds: crate::UnityEngine::Vector2,
            pub _startScale: f32,
        }
        methods {
            inst fn Awake();
            ctor fn New();
            inst fn Scale(value: f32);
            virtual(4) fn SetValue(groupId: i32, elementId: i32, value: f32);
            virtual(5) fn TriggerValue(groupId: i32, elementId: i32, value: f32);
            inst fn _ctor() = ".ctor";
        }
    }
}
