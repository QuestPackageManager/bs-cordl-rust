use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Component")]
cordl_type! {
    #[il2cpp("UnityEngine", "Component", feature = "UnityEngine+Component")]
    class Component: crate::UnityEngine::Object {
        methods {
            inst fn BroadcastMessage(methodName: __il::Gc<__il::Il2CppString>, parameter: __il::Gc<__il::Il2CppObject>, options: crate::UnityEngine::SendMessageOptions);
            static fn BroadcastMessage_Injected(_unity_self: crate::System::IntPtr, methodName: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, parameter: __il::Gc<__il::Il2CppObject>, options: crate::UnityEngine::SendMessageOptions);
            inst fn CompareTag(tag: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn GetComponentFastPath(_cordl_type: __il::Gc<crate::System::Type>, oneFurtherThanResultValue: crate::System::IntPtr);
            static fn GetComponentFastPath_Injected(_unity_self: crate::System::IntPtr, _cordl_type: __il::Gc<crate::System::Type>, oneFurtherThanResultValue: crate::System::IntPtr);
            inst fn GetComponentInChildren_2<T>() -> T = "GetComponentInChildren";
            inst fn GetComponentInChildren_Type__cordl_bool0(t: __il::Gc<crate::System::Type>, includeInactive: bool) -> __il::Gc<crate::UnityEngine::Component> = "GetComponentInChildren";
            inst fn GetComponentInChildren__cordl_bool1<T>(includeInactive: bool) -> T = "GetComponentInChildren";
            inst fn GetComponentInParent_1<T>() -> T = "GetComponentInParent";
            inst fn GetComponentInParent_Type__cordl_bool0(t: __il::Gc<crate::System::Type>, includeInactive: bool) -> __il::Gc<crate::UnityEngine::Component> = "GetComponentInParent";
            inst fn GetComponent_1<T>() -> T = "GetComponent";
            inst fn GetComponent_Il2CppString2(_cordl_type: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::Component> = "GetComponent";
            static fn GetComponent_Injected(_unity_self: crate::System::IntPtr, _cordl_type: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>) -> crate::System::IntPtr;
            inst fn GetComponent_Type0(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::UnityEngine::Component> = "GetComponent";
            inst fn GetComponentsForListInternal(searchType: __il::Gc<crate::System::Type>, resultList: __il::Gc<__il::Il2CppObject>);
            static fn GetComponentsForListInternal_Injected(_unity_self: crate::System::IntPtr, searchType: __il::Gc<crate::System::Type>, resultList: __il::Gc<__il::Il2CppObject>);
            inst fn GetComponentsInChildren_3<T>() -> __il::Gc<__il::Il2CppArray<T>> = "GetComponentsInChildren";
            inst fn GetComponentsInChildren_List_1_4<T>(results: __il::Gc<crate::System::Collections::Generic::List_1<T>>) = "GetComponentsInChildren";
            inst fn GetComponentsInChildren_Type__cordl_bool0(t: __il::Gc<crate::System::Type>, includeInactive: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Component>>> = "GetComponentsInChildren";
            inst fn GetComponentsInChildren__cordl_bool1<T>(includeInactive: bool) -> __il::Gc<__il::Il2CppArray<T>> = "GetComponentsInChildren";
            inst fn GetComponentsInChildren__cordl_bool_List_1_2<T>(includeInactive: bool, result: __il::Gc<crate::System::Collections::Generic::List_1<T>>) = "GetComponentsInChildren";
            inst fn GetComponentsInParent_3<T>() -> __il::Gc<__il::Il2CppArray<T>> = "GetComponentsInParent";
            inst fn GetComponentsInParent_Type__cordl_bool0(t: __il::Gc<crate::System::Type>, includeInactive: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Component>>> = "GetComponentsInParent";
            inst fn GetComponentsInParent__cordl_bool1<T>(includeInactive: bool) -> __il::Gc<__il::Il2CppArray<T>> = "GetComponentsInParent";
            inst fn GetComponentsInParent__cordl_bool_List_1_2<T>(includeInactive: bool, results: __il::Gc<crate::System::Collections::Generic::List_1<T>>) = "GetComponentsInParent";
            inst fn GetComponents_3<T>() -> __il::Gc<__il::Il2CppArray<T>> = "GetComponents";
            inst fn GetComponents_List_1_2<T>(results: __il::Gc<crate::System::Collections::Generic::List_1<T>>) = "GetComponents";
            inst fn GetComponents_Type0(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Component>>> = "GetComponents";
            inst fn GetComponents_Type_List_1_1(_cordl_type: __il::Gc<crate::System::Type>, results: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Component>>>) = "GetComponents";
            ctor fn New();
            inst fn SendMessage(methodName: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppObject>, options: crate::UnityEngine::SendMessageOptions);
            static fn SendMessage_Injected(_unity_self: crate::System::IntPtr, methodName: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, value: __il::Gc<__il::Il2CppObject>, options: crate::UnityEngine::SendMessageOptions);
            inst fn TryGetComponent_ByRefMut1<T>(component: __il::ByRefMut<T>) -> bool = "TryGetComponent";
            inst fn TryGetComponent_Type_ByRefMut0(_cordl_type: __il::Gc<crate::System::Type>, component: __il::ByRefMut<__il::Gc<crate::UnityEngine::Component>>) -> bool = "TryGetComponent";
            inst fn _ctor() = ".ctor";
            inst fn get_gameObject() -> __il::Gc<crate::UnityEngine::GameObject>;
            static fn get_gameObject_Injected(_unity_self: crate::System::IntPtr) -> crate::System::IntPtr;
            inst fn get_tag() -> __il::Gc<__il::Il2CppString>;
            inst fn get_transform() -> __il::Gc<crate::UnityEngine::Transform>;
            static fn get_transform_Injected(_unity_self: crate::System::IntPtr) -> crate::System::IntPtr;
            inst fn set_tag(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
