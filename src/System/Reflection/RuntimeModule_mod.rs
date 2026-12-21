use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+RuntimeModule")]
cordl_type! {
    #[il2cpp("System.Reflection", "RuntimeModule", feature = "System+Reflection+RuntimeModule")]
    class RuntimeModule: crate::System::Reflection::Module {
        fields {
            pub _impl: crate::System::IntPtr,
            pub assembly: __il::Gc<crate::System::Reflection::Assembly>,
            pub fqname: __il::Gc<__il::Il2CppString>,
            pub name: __il::Gc<__il::Il2CppString>,
            pub scopename: __il::Gc<__il::Il2CppString>,
            pub is_resource: bool,
            pub token: i32,
        }
        methods {
            virtual(14) fn GetCustomAttributes_Type__cordl_bool1(attributeType: __il::Gc<crate::System::Type>, inherit: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>> = "GetCustomAttributes";
            virtual(13) fn GetCustomAttributes__cordl_bool0(inherit: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>> = "GetCustomAttributes";
            static fn GetGuidInternal(_cordl_module: crate::System::IntPtr, guid: __il::Gc<__il::Il2CppArray<u8>>);
            virtual(16) fn GetModuleVersionId() -> crate::System::Guid;
            virtual(15) fn GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn GetRuntimeAssembly() -> __il::Gc<crate::System::Reflection::RuntimeAssembly>;
            virtual(12) fn IsDefined(attributeType: __il::Gc<crate::System::Type>, inherit: bool) -> bool;
            virtual(11) fn IsResource() -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(8) fn get_Assembly() -> __il::Gc<crate::System::Reflection::Assembly>;
            virtual(9) fn get_ModuleVersionId() -> crate::System::Guid;
            virtual(10) fn get_ScopeName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
