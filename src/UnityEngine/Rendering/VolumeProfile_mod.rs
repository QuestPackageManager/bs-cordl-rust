use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+VolumeProfile")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "VolumeProfile", feature = "UnityEngine+Rendering+VolumeProfile")]
    class VolumeProfile: crate::UnityEngine::ScriptableObject {
        fields {
            pub components: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Rendering::VolumeComponent>>>,
            pub isDirty: bool,
        }
        methods {
            inst fn Add_Type__cordl_bool1(_cordl_type: __il::Gc<crate::System::Type>, overrides: bool) -> __il::Gc<crate::UnityEngine::Rendering::VolumeComponent> = "Add";
            inst fn Add__cordl_bool0<T>(overrides: bool) -> T = "Add";
            inst fn GetComponentListHashCode() -> i32;
            virtual(2) fn GetHashCode() -> i32;
            inst fn HasSubclassOf(_cordl_type: __il::Gc<crate::System::Type>) -> bool;
            inst fn Has_0<T>() -> bool = "Has";
            inst fn Has_Type1(_cordl_type: __il::Gc<crate::System::Type>) -> bool = "Has";
            ctor fn New();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn Remove_0<T>() = "Remove";
            inst fn Remove_Type1(_cordl_type: __il::Gc<crate::System::Type>) = "Remove";
            inst fn Reset();
            inst fn Sanitize();
            inst fn TryGetAllSubclassOf<T>(_cordl_type: __il::Gc<crate::System::Type>, result: __il::Gc<crate::System::Collections::Generic::List_1<T>>) -> bool;
            inst fn TryGetSubclassOf<T>(_cordl_type: __il::Gc<crate::System::Type>, component: __il::ByRefMut<T>) -> bool;
            inst fn TryGet_ByRefMut0<T>(component: __il::ByRefMut<T>) -> bool = "TryGet";
            inst fn TryGet_Type_ByRefMut1<T>(_cordl_type: __il::Gc<crate::System::Type>, component: __il::ByRefMut<T>) -> bool = "TryGet";
            inst fn _ctor() = ".ctor";
        }
    }
}
