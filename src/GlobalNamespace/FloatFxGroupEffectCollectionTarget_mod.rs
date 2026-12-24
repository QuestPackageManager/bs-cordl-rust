use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_FloatFxGroupEffectCollectionTarget")]
cordl_type! {
    #[il2cpp("", "FloatFxGroupEffectCollectionTarget", feature = "FloatFxGroupEffectCollectionTarget")]
    class FloatFxGroupEffectCollectionTarget: crate::GlobalNamespace::FloatFxGroupEffectTarget, marker = UnityObject {
        fields {
            pub _floatFxGroupEffectTargets: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::FloatFxGroupEffectTarget>>>,
        }
        methods {
            ctor fn New();
            virtual(4) fn SetValue(groupId: i32, elementId: i32, value: f32);
            virtual(5) fn TriggerValue(groupId: i32, elementId: i32, value: f32);
            inst fn _ctor() = ".ctor";
        }
    }
}
