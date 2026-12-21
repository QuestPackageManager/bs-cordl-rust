use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Serialization+SerializationBinderAdapter")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Serialization", "SerializationBinderAdapter", feature = "Newtonsoft+Json+Serialization+SerializationBinderAdapter")]
    class SerializationBinderAdapter: __il::Il2CppObject {
        implements {
            crate::Newtonsoft::Json::Serialization::ISerializationBinder,
        }
        fields {
            pub SerializationBinder: __il::Gc<crate::System::Runtime::Serialization::SerializationBinder>,
        }
        methods {
            inst fn BindToName(serializedType: __il::Gc<crate::System::Type>, assemblyName: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, typeName: __il::ByRefMut<__il::Gc<__il::Il2CppString>>);
            inst fn BindToType(assemblyName: __il::Gc<__il::Il2CppString>, typeName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Type>;
            ctor fn New(serializationBinder: __il::Gc<crate::System::Runtime::Serialization::SerializationBinder>);
            inst fn _ctor(serializationBinder: __il::Gc<crate::System::Runtime::Serialization::SerializationBinder>) = ".ctor";
        }
    }
}
