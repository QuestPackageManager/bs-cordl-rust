use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ValueType")]
cordl_type! {
    #[il2cpp("System", "ValueType", feature = "System+ValueType")]
    class ValueType: __il::Il2CppObject, contract = ValueType_Methods {
        methods {
            static fn DefaultEquals(o1: __il::Gc<__il::Il2CppObject>, o2: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            static fn InternalEquals(o1: __il::Gc<__il::Il2CppObject>, o2: __il::Gc<__il::Il2CppObject>, fields: __il::ByRefMut<__il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>>) -> bool;
            static fn InternalGetHashCode(o: __il::Gc<__il::Il2CppObject>, fields: __il::ByRefMut<__il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>>) -> i32;
            ctor fn New();
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
        }
    }
}
