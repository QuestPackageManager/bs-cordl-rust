use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+SerializationBinder")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "SerializationBinder", feature = "System+Runtime+Serialization+SerializationBinder")]
    class SerializationBinder: __il::Il2CppObject, contract = SerializationBinder_Methods {
        methods {
            virtual(4) fn BindToName(serializedType: __il::Gc<crate::System::Type>, assemblyName: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, typeName: __il::ByRefMut<__il::Gc<__il::Il2CppString>>);
            abstract(5) fn BindToType(assemblyName: __il::Gc<__il::Il2CppString>, typeName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Type>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
