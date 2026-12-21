use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Object")]
cordl_type! {
    #[il2cpp("System", "Object", feature = "System+Object")]
    class Object: __il::Il2CppObject {
        methods {
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            static fn Equals_Il2CppObject1(objA: __il::Gc<__il::Il2CppObject>, objB: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn FieldGetter(typeName: __il::Gc<__il::Il2CppString>, fieldName: __il::Gc<__il::Il2CppString>, val: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>);
            inst fn FieldSetter(typeName: __il::Gc<__il::Il2CppString>, fieldName: __il::Gc<__il::Il2CppString>, val: __il::Gc<__il::Il2CppObject>);
            virtual(1) fn Finalize();
            virtual(2) fn GetHashCode() -> i32;
            inst fn GetType() -> __il::Gc<crate::System::Type>;
            static fn InternalGetHashCode(o: __il::Gc<__il::Il2CppObject>) -> i32;
            inst fn MemberwiseClone() -> __il::Gc<__il::Il2CppObject>;
            ctor fn New();
            static fn ReferenceEquals(objA: __il::Gc<__il::Il2CppObject>, objB: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
        }
    }
}
