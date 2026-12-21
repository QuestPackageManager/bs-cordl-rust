use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+RuntimeEventInfo")]
cordl_type! {
    #[il2cpp("System.Reflection", "RuntimeEventInfo", feature = "System+Reflection+RuntimeEventInfo")]
    class RuntimeEventInfo: crate::System::Reflection::EventInfo {
        implements {
            crate::System::Runtime::Serialization::ISerializable,
        }
        fields {
            pub klass: crate::System::IntPtr,
            pub handle: crate::System::IntPtr,
        }
        methods {
            virtual(18) fn GetAddMethod(nonPublic: bool) -> __il::Gc<crate::System::Reflection::MethodInfo>;
            inst fn GetBindingFlags() -> crate::System::Reflection::BindingFlags;
            virtual(14) fn GetCustomAttributes_Type__cordl_bool1(attributeType: __il::Gc<crate::System::Type>, inherit: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>> = "GetCustomAttributes";
            virtual(13) fn GetCustomAttributes__cordl_bool0(inherit: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>> = "GetCustomAttributes";
            inst fn GetDeclaringTypeInternal() -> __il::Gc<crate::System::RuntimeType>;
            static fn GetEventInfo(ev: __il::Gc<crate::System::Reflection::RuntimeEventInfo>) -> crate::System::Reflection::MonoEventInfo;
            inst fn GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            virtual(20) fn GetRaiseMethod(nonPublic: bool) -> __il::Gc<crate::System::Reflection::MethodInfo>;
            virtual(19) fn GetRemoveMethod(nonPublic: bool) -> __il::Gc<crate::System::Reflection::MethodInfo>;
            inst fn GetRuntimeModule() -> __il::Gc<crate::System::Reflection::RuntimeModule>;
            virtual(12) fn IsDefined(attributeType: __il::Gc<crate::System::Type>, inherit: bool) -> bool;
            ctor fn New();
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
            inst fn get_BindingFlags() -> crate::System::Reflection::BindingFlags;
            virtual(9) fn get_DeclaringType() -> __il::Gc<crate::System::Type>;
            virtual(15) fn get_MetadataToken() -> i32;
            virtual(11) fn get_Module() -> __il::Gc<crate::System::Reflection::Module>;
            virtual(8) fn get_Name() -> __il::Gc<__il::Il2CppString>;
            virtual(10) fn get_ReflectedType() -> __il::Gc<crate::System::Type>;
            inst fn get_ReflectedTypeInternal() -> __il::Gc<crate::System::RuntimeType>;
            static fn get_event_info(ev: __il::Gc<crate::System::Reflection::RuntimeEventInfo>, info: __il::ByRefMut<crate::System::Reflection::MonoEventInfo>);
            static fn get_metadata_token(monoEvent: __il::Gc<crate::System::Reflection::RuntimeEventInfo>) -> i32;
        }
    }
}
