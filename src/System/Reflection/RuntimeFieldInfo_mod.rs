use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+RuntimeFieldInfo")]
cordl_type! {
    #[il2cpp("System.Reflection", "RuntimeFieldInfo", feature = "System+Reflection+RuntimeFieldInfo")]
    class RuntimeFieldInfo: crate::System::Reflection::RtFieldInfo {
        implements {
            crate::System::Runtime::Serialization::ISerializable,
        }
        fields {
            pub klass: crate::System::IntPtr,
            pub fhandle: crate::System::RuntimeFieldHandle,
            pub name: __il::Gc<__il::Il2CppString>,
            pub _cordl_type: __il::Gc<crate::System::Type>,
            pub attrs: crate::System::Reflection::FieldAttributes,
        }
        methods {
            virtual(34) fn CheckConsistency(target: __il::Gc<__il::Il2CppObject>);
            inst fn CheckGeneric();
            virtual(14) fn GetCustomAttributes_Type__cordl_bool1(attributeType: __il::Gc<crate::System::Type>, inherit: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>> = "GetCustomAttributes";
            virtual(13) fn GetCustomAttributes__cordl_bool0(inherit: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>> = "GetCustomAttributes";
            inst fn GetDeclaringTypeInternal() -> __il::Gc<crate::System::RuntimeType>;
            virtual(31) fn GetFieldOffset() -> i32;
            inst fn GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn GetParentType(declaring: bool) -> __il::Gc<crate::System::Type>;
            virtual(30) fn GetRawConstantValue() -> __il::Gc<__il::Il2CppObject>;
            inst fn GetRuntimeModule() -> __il::Gc<crate::System::Reflection::RuntimeModule>;
            virtual(26) fn GetValue(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            inst fn GetValueInternal(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            virtual(12) fn IsDefined(attributeType: __il::Gc<crate::System::Type>, inherit: bool) -> bool;
            ctor fn New();
            inst fn ResolveType() -> __il::Gc<crate::System::Type>;
            virtual(28) fn SetValue(obj: __il::Gc<__il::Il2CppObject>, val: __il::Gc<__il::Il2CppObject>, invokeAttr: crate::System::Reflection::BindingFlags, binder: __il::Gc<crate::System::Reflection::Binder>, culture: __il::Gc<crate::System::Globalization::CultureInfo>);
            virtual(29) fn SetValueDirect(obj: crate::System::TypedReference, value: __il::Gc<__il::Il2CppObject>);
            static fn SetValueInternal(fi: __il::Gc<crate::System::Reflection::FieldInfo>, obj: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppObject>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            virtual(32) fn UnsafeGetValue(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            virtual(33) fn UnsafeSetValue(obj: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppObject>, invokeAttr: crate::System::Reflection::BindingFlags, binder: __il::Gc<crate::System::Reflection::Binder>, culture: __il::Gc<crate::System::Globalization::CultureInfo>);
            inst fn _ctor() = ".ctor";
            virtual(16) fn get_Attributes() -> crate::System::Reflection::FieldAttributes;
            inst fn get_BindingFlags() -> crate::System::Reflection::BindingFlags;
            virtual(9) fn get_DeclaringType() -> __il::Gc<crate::System::Type>;
            virtual(25) fn get_FieldHandle() -> crate::System::RuntimeFieldHandle;
            virtual(17) fn get_FieldType() -> __il::Gc<crate::System::Type>;
            virtual(15) fn get_MetadataToken() -> i32;
            virtual(11) fn get_Module() -> __il::Gc<crate::System::Reflection::Module>;
            virtual(8) fn get_Name() -> __il::Gc<__il::Il2CppString>;
            virtual(10) fn get_ReflectedType() -> __il::Gc<crate::System::Type>;
            inst fn get_ReflectedTypeInternal() -> __il::Gc<crate::System::RuntimeType>;
            static fn get_metadata_token(monoField: __il::Gc<crate::System::Reflection::RuntimeFieldInfo>) -> i32;
        }
    }
}
