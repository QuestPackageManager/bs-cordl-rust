use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Utilities+DynamicProxy_1")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Utilities", "DynamicProxy`1", feature = "Newtonsoft+Json+Utilities+DynamicProxy_1")]
    class DynamicProxy_1<T>: __il::Il2CppObject {
        methods {
            virtual(4) fn GetDynamicMemberNames(instance: T) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>;
            ctor fn New();
            virtual(5) fn TryBinaryOperation(instance: T, binder: __il::Gc<crate::System::Dynamic::BinaryOperationBinder>, arg: __il::Gc<__il::Il2CppObject>, result: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>) -> bool;
            virtual(6) fn TryConvert(instance: T, binder: __il::Gc<crate::System::Dynamic::ConvertBinder>, result: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>) -> bool;
            virtual(7) fn TryCreateInstance(instance: T, binder: __il::Gc<crate::System::Dynamic::CreateInstanceBinder>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, result: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>) -> bool;
            virtual(8) fn TryDeleteIndex(instance: T, binder: __il::Gc<crate::System::Dynamic::DeleteIndexBinder>, indexes: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> bool;
            virtual(9) fn TryDeleteMember(instance: T, binder: __il::Gc<crate::System::Dynamic::DeleteMemberBinder>) -> bool;
            virtual(10) fn TryGetIndex(instance: T, binder: __il::Gc<crate::System::Dynamic::GetIndexBinder>, indexes: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, result: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>) -> bool;
            virtual(11) fn TryGetMember(instance: T, binder: __il::Gc<crate::System::Dynamic::GetMemberBinder>, result: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>) -> bool;
            virtual(12) fn TryInvoke(instance: T, binder: __il::Gc<crate::System::Dynamic::InvokeBinder>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, result: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>) -> bool;
            virtual(13) fn TryInvokeMember(instance: T, binder: __il::Gc<crate::System::Dynamic::InvokeMemberBinder>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, result: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>) -> bool;
            virtual(14) fn TrySetIndex(instance: T, binder: __il::Gc<crate::System::Dynamic::SetIndexBinder>, indexes: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, value: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(15) fn TrySetMember(instance: T, binder: __il::Gc<crate::System::Dynamic::SetMemberBinder>, value: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(16) fn TryUnaryOperation(instance: T, binder: __il::Gc<crate::System::Dynamic::UnaryOperationBinder>, result: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>) -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}
