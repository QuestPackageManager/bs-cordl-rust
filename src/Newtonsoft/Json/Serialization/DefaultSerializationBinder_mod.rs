use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Serialization+DefaultSerializationBinder")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Serialization", "DefaultSerializationBinder", feature = "Newtonsoft+Json+Serialization+DefaultSerializationBinder")]
    class DefaultSerializationBinder: crate::System::Runtime::Serialization::SerializationBinder {
        implements {
            crate::Newtonsoft::Json::Serialization::ISerializationBinder,
        }
        fields {
            pub _typeCache: __il::Gc<crate::Newtonsoft::Json::Utilities::ThreadSafeStore_2<crate::Newtonsoft::Json::Utilities::StructMultiKey_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>, __il::Gc<crate::System::Type>>>,
        }
        methods {
            virtual(4) fn BindToName(serializedType: __il::Gc<crate::System::Type>, assemblyName: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, typeName: __il::ByRefMut<__il::Gc<__il::Il2CppString>>);
            virtual(5) fn BindToType(assemblyName: __il::Gc<__il::Il2CppString>, typeName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Type>;
            inst fn GetGenericTypeFromTypeName(typeName: __il::Gc<__il::Il2CppString>, assembly: __il::Gc<crate::System::Reflection::Assembly>) -> __il::Gc<crate::System::Type>;
            inst fn GetTypeByName(typeNameKey: crate::Newtonsoft::Json::Utilities::StructMultiKey_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>) -> __il::Gc<crate::System::Type>;
            inst fn GetTypeFromTypeNameKey(typeNameKey: crate::Newtonsoft::Json::Utilities::StructMultiKey_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>) -> __il::Gc<crate::System::Type>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
