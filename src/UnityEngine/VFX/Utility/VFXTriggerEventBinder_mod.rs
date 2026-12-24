use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VFX+Utility+VFXTriggerEventBinder")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX.Utility", "VFXTriggerEventBinder", feature = "UnityEngine+VFX+Utility+VFXTriggerEventBinder")]
    class VFXTriggerEventBinder: crate::UnityEngine::VFX::Utility::VFXEventBinderBase, marker = UnityObject {
        fields {
            pub colliders: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Collider>>>,
            pub activation: crate::UnityEngine::VFX::Utility::VFXTriggerEventBinder_Activation,
            pub positionParameter: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>,
        }
        types {
            #[cfg(feature = "UnityEngine+VFX+Utility+VFXTriggerEventBinder+Activation")]
            pub Activation = crate::UnityEngine::VFX::Utility::VFXTriggerEventBinder_Activation;
        }
        methods {
            ctor fn New();
            inst fn OnTriggerEnter(other: __il::Gc<crate::UnityEngine::Collider>);
            inst fn OnTriggerExit(other: __il::Gc<crate::UnityEngine::Collider>);
            inst fn OnTriggerStay(other: __il::Gc<crate::UnityEngine::Collider>);
            virtual(5) fn SetEventAttribute(parameters: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+VFX+Utility+VFXTriggerEventBinder+Activation")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX.Utility", "VFXTriggerEventBinder/Activation")]
    enum VFXTriggerEventBinder_Activation: i32 {
        OnEnter = 0i32,
        OnExit = 1i32,
        OnStay = 2i32,
    }
}
