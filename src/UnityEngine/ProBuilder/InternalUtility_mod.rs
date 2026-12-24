use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+InternalUtility")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "InternalUtility", feature = "UnityEngine+ProBuilder+InternalUtility")]
    class InternalUtility: __il::Il2CppObject {
        methods {
            static fn ControlKeyString(character: __il::Il2CppChar) -> __il::Gc<__il::Il2CppString>;
            static fn DemandComponent_Component0<T>(component: __il::Gc<crate::UnityEngine::Component>) -> T = "DemandComponent";
            static fn DemandComponent_GameObject1<T>(gameObject: __il::Gc<crate::UnityEngine::GameObject>) -> T = "DemandComponent";
            static fn EmptyGameObjectWithTransform(t: __il::Gc<crate::UnityEngine::Transform>) -> __il::Gc<crate::UnityEngine::GameObject>;
            static fn GetComponents_GameObject0<T>(go: __il::Gc<crate::UnityEngine::GameObject>) -> __il::Gc<__il::Il2CppArray<T>> = "GetComponents";
            static fn GetComponents_IEnumerable_1_1<T>(transforms: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::Transform>>>) -> __il::Gc<__il::Il2CppArray<T>> = "GetComponents";
            static fn GetObjectId(o: __il::Gc<crate::UnityEngine::Object>) -> i32;
            static fn MeshGameObjectWithTransform(name: __il::Gc<__il::Il2CppString>, t: __il::Gc<crate::UnityEngine::Transform>, mesh: __il::Gc<crate::UnityEngine::Mesh>, mat: __il::Gc<crate::UnityEngine::Material>, inheritParent: bool) -> __il::Gc<crate::UnityEngine::GameObject>;
            static fn NextEnumValue<T>(current: T) -> T;
            static fn TryParseColor(value: __il::Gc<__il::Il2CppString>, col: __il::ByRefMut<crate::UnityEngine::Color>) -> bool;
        }
    }
}
