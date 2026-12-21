use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+SerializationFieldInfo")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "SerializationFieldInfo", feature = "System+Runtime+Serialization+SerializationFieldInfo")]
    class SerializationFieldInfo: crate::System::Reflection::FieldInfo {
        fields {
            pub m_field: __il::Gc<crate::System::Reflection::RuntimeFieldInfo>,
            pub m_serializationName: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(14) fn GetCustomAttributes_Type__cordl_bool1(attributeType: __il::Gc<crate::System::Type>, inherit: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>> = "GetCustomAttributes";
            virtual(13) fn GetCustomAttributes__cordl_bool0(inherit: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>> = "GetCustomAttributes";
            virtual(26) fn GetValue(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            inst fn InternalGetValue(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            inst fn InternalSetValue(obj: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppObject>, invokeAttr: crate::System::Reflection::BindingFlags, binder: __il::Gc<crate::System::Reflection::Binder>, culture: __il::Gc<crate::System::Globalization::CultureInfo>);
            virtual(12) fn IsDefined(attributeType: __il::Gc<crate::System::Type>, inherit: bool) -> bool;
            ctor fn New(field: __il::Gc<crate::System::Reflection::RuntimeFieldInfo>, namePrefix: __il::Gc<__il::Il2CppString>);
            virtual(28) fn SetValue(obj: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppObject>, invokeAttr: crate::System::Reflection::BindingFlags, binder: __il::Gc<crate::System::Reflection::Binder>, culture: __il::Gc<crate::System::Globalization::CultureInfo>);
            inst fn _ctor(field: __il::Gc<crate::System::Reflection::RuntimeFieldInfo>, namePrefix: __il::Gc<__il::Il2CppString>) = ".ctor";
            virtual(16) fn get_Attributes() -> crate::System::Reflection::FieldAttributes;
            virtual(9) fn get_DeclaringType() -> __il::Gc<crate::System::Type>;
            virtual(25) fn get_FieldHandle() -> crate::System::RuntimeFieldHandle;
            inst fn get_FieldInfo() -> __il::Gc<crate::System::Reflection::RuntimeFieldInfo>;
            virtual(17) fn get_FieldType() -> __il::Gc<crate::System::Type>;
            virtual(15) fn get_MetadataToken() -> i32;
            virtual(11) fn get_Module() -> __il::Gc<crate::System::Reflection::Module>;
            virtual(8) fn get_Name() -> __il::Gc<__il::Il2CppString>;
            virtual(10) fn get_ReflectedType() -> __il::Gc<crate::System::Type>;
        }
    }
}
