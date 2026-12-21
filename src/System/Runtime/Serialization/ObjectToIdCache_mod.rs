use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+ObjectToIdCache")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "ObjectToIdCache", feature = "System+Runtime+Serialization+ObjectToIdCache")]
    class ObjectToIdCache: __il::Il2CppObject {
        fields {
            pub m_currentCount: i32,
            pub m_ids: __il::Gc<__il::Il2CppArray<i32>>,
            pub m_objs: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>,
            pub m_isWrapped: __il::Gc<__il::Il2CppArray<bool>>,
        }
        methods {
            inst fn ComputeStartPosition(o: __il::Gc<__il::Il2CppObject>) -> i32;
            inst fn FindElement(obj: __il::Gc<__il::Il2CppObject>, isEmpty: __il::ByRefMut<bool>, isWrapped: __il::ByRefMut<bool>) -> i32;
            inst fn GetId(obj: __il::Gc<__il::Il2CppObject>, newId: __il::ByRefMut<bool>) -> i32;
            static fn GetPrime(min: i32) -> i32;
            static fn IsPrime(candidate: i32) -> bool;
            ctor fn New();
            inst fn ReassignId(oldObjId: i32, oldObj: __il::Gc<__il::Il2CppObject>, newObj: __il::Gc<__il::Il2CppObject>) -> i32;
            inst fn Rehash();
            inst fn RemoveAt(position: i32);
            inst fn _ctor() = ".ctor";
        }
    }
}
