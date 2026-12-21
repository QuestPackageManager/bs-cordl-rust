use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+Formatters+Binary+SerStack")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization.Formatters.Binary", "SerStack", feature = "System+Runtime+Serialization+Formatters+Binary+SerStack")]
    class SerStack: __il::Il2CppObject {
        fields {
            pub objects: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>,
            pub stackId: __il::Gc<__il::Il2CppString>,
            pub top: i32,
        }
        methods {
            inst fn IncreaseCapacity();
            inst fn IsEmpty() -> bool;
            ctor fn New(stackId: __il::Gc<__il::Il2CppString>);
            inst fn Peek() -> __il::Gc<__il::Il2CppObject>;
            inst fn PeekPeek() -> __il::Gc<__il::Il2CppObject>;
            inst fn Pop() -> __il::Gc<__il::Il2CppObject>;
            inst fn Push(obj: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor(stackId: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
