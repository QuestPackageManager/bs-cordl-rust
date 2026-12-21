use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+RuntimeAssembly")]
cordl_type! {
    #[il2cpp("System.Reflection", "RuntimeAssembly", feature = "System+Reflection+RuntimeAssembly")]
    class RuntimeAssembly: crate::System::Reflection::Assembly {
        fields {
            pub _mono_assembly: crate::System::IntPtr,
            pub _evidence: __il::Gc<__il::Il2CppObject>,
            pub resolve_event_holder: __il::Gc<crate::System::Reflection::Assembly_ResolveEventHolder>,
            pub _minimum: __il::Gc<__il::Il2CppObject>,
            pub _optional: __il::Gc<__il::Il2CppObject>,
            pub _refuse: __il::Gc<__il::Il2CppObject>,
            pub _granted: __il::Gc<__il::Il2CppObject>,
            pub _denied: __il::Gc<__il::Il2CppObject>,
            pub fromByteArray: bool,
            pub assemblyName: __il::Gc<__il::Il2CppString>,
        }
        types {
            #[cfg(feature = "System+Reflection+RuntimeAssembly+UnmanagedMemoryStreamForModule")]
            pub UnmanagedMemoryStreamForModule = crate::System::Reflection::RuntimeAssembly_UnmanagedMemoryStreamForModule;
        }
        methods {
            virtual(0) fn Equals(o: __il::Gc<__il::Il2CppObject>) -> bool;
            static fn GetAotId() -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn GetAotIdInternal(aotid: __il::Gc<__il::Il2CppArray<u8>>) -> bool;
            static fn GetCodeBase(a: __il::Gc<crate::System::Reflection::Assembly>, escaped: bool) -> __il::Gc<__il::Il2CppString>;
            virtual(15) fn GetCustomAttributes_Type__cordl_bool1(attributeType: __il::Gc<crate::System::Type>, inherit: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>> = "GetCustomAttributes";
            virtual(14) fn GetCustomAttributes__cordl_bool0(inherit: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>> = "GetCustomAttributes";
            virtual(2) fn GetHashCode() -> i32;
            virtual(25) fn GetManifestResourceInfo(resourceName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Reflection::ManifestResourceInfo>;
            inst fn GetManifestResourceInfoInternal(name: __il::Gc<__il::Il2CppString>, info: __il::Gc<crate::System::Reflection::ManifestResourceInfo>) -> bool;
            inst fn GetManifestResourceInternal(name: __il::Gc<__il::Il2CppString>, _cordl_size: __il::ByRefMut<i32>, _cordl_module: __il::ByRefMut<__il::Gc<crate::System::Reflection::Module>>) -> crate::System::IntPtr;
            virtual(24) fn GetManifestResourceNames() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            virtual(16) fn GetManifestResourceStream(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::IO::Stream>;
            virtual(28) fn GetModule(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Reflection::Module>;
            virtual(30) fn GetModules(getResourceModules: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::Module>>>;
            virtual(23) fn GetModulesInternal() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::Module>>>;
            virtual(21) fn GetName(copiedName: bool) -> __il::Gc<crate::System::Reflection::AssemblyName>;
            virtual(12) fn GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            virtual(29) fn GetReferencedAssemblies() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::AssemblyName>>>;
            virtual(27) fn GetType(name: __il::Gc<__il::Il2CppString>, throwOnError: bool, ignoreCase: bool) -> __il::Gc<crate::System::Type>;
            virtual(13) fn IsDefined(attributeType: __il::Gc<crate::System::Type>, inherit: bool) -> bool;
            static fn LoadWithPartialNameInternal_AssemblyName1(an: __il::Gc<crate::System::Reflection::AssemblyName>, securityEvidence: __il::Gc<crate::System::Security::Policy::Evidence>, stackMark: __il::ByRefMut<crate::System::Threading::StackCrawlMark>) -> __il::Gc<crate::System::Reflection::RuntimeAssembly> = "LoadWithPartialNameInternal";
            static fn LoadWithPartialNameInternal_Il2CppString0(partialName: __il::Gc<__il::Il2CppString>, securityEvidence: __il::Gc<crate::System::Security::Policy::Evidence>, stackMark: __il::ByRefMut<crate::System::Threading::StackCrawlMark>) -> __il::Gc<crate::System::Reflection::RuntimeAssembly> = "LoadWithPartialNameInternal";
            ctor fn New();
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
            virtual(8) fn get_CodeBase() -> __il::Gc<__il::Il2CppString>;
            virtual(9) fn get_FullName() -> __il::Gc<__il::Il2CppString>;
            virtual(11) fn get_Location() -> __il::Gc<__il::Il2CppString>;
            virtual(10) fn get_MonoAssembly() -> crate::System::IntPtr;
            virtual(26) fn get_ReflectionOnly() -> bool;
            static fn get_code_base(a: __il::Gc<crate::System::Reflection::Assembly>, escaped: bool) -> __il::Gc<__il::Il2CppString>;
            static fn get_fullname(a: __il::Gc<crate::System::Reflection::Assembly>) -> __il::Gc<__il::Il2CppString>;
            inst fn get_location() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_System+Reflection+RuntimeAssembly+UnmanagedMemoryStreamForModule")]
cordl_type! {
    #[il2cpp("System.Reflection", "RuntimeAssembly/UnmanagedMemoryStreamForModule", feature = "System+Reflection+RuntimeAssembly+UnmanagedMemoryStreamForModule")]
    class RuntimeAssembly_UnmanagedMemoryStreamForModule: crate::System::IO::UnmanagedMemoryStream {
        fields {
            pub _cordl_module: __il::Gc<crate::System::Reflection::Module>,
        }
        methods {
            virtual(22) fn Dispose(disposing: bool);
            ctor fn New(pointer: __il::Gc<__il::Il2CppObject>, length: i64, _cordl_module: __il::Gc<crate::System::Reflection::Module>);
            inst fn _ctor(pointer: __il::Gc<__il::Il2CppObject>, length: i64, _cordl_module: __il::Gc<crate::System::Reflection::Module>) = ".ctor";
        }
    }
}
