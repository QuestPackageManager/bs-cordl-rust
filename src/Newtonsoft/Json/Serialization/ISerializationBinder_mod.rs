use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Serialization+ISerializationBinder")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Serialization", "ISerializationBinder", feature = "Newtonsoft+Json+Serialization+ISerializationBinder")]
    interface ISerializationBinder, contract = ISerializationBinder_Methods {
        methods {
            virtual(1) fn BindToName(serializedType: __il::Gc<crate::System::Type>, assemblyName: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, typeName: __il::ByRefMut<__il::Gc<__il::Il2CppString>>);
            virtual(0) fn BindToType(assemblyName: __il::Gc<__il::Il2CppString>, typeName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Type>;
        }
    }
}
