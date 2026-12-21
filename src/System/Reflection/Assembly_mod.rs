use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+Assembly")]
cordl_type! {
    #[il2cpp("System.Reflection", "Assembly", feature = "System+Reflection+Assembly")]
    class Assembly: __il::Il2CppObject {
        implements {
            crate::System::Reflection::ICustomAttributeProvider,
            crate::System::Runtime::InteropServices::_Assembly,
            crate::System::Runtime::Serialization::ISerializable,
        }
        types {
            #[cfg(feature = "System+Reflection+Assembly+ResolveEventHolder")]
            pub ResolveEventHolder = crate::System::Reflection::Assembly_ResolveEventHolder;
        }
        methods {
            static fn CreateNIE() -> __il::Gc<crate::System::Exception>;
            virtual(0) fn Equals(o: __il::Gc<__il::Il2CppObject>) -> bool;
            static fn GetAssembly(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Reflection::Assembly>;
            static fn GetCallingAssembly() -> __il::Gc<crate::System::Reflection::Assembly>;
            virtual(15) fn GetCustomAttributes_Type__cordl_bool1(attributeType: __il::Gc<crate::System::Type>, inherit: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>> = "GetCustomAttributes";
            virtual(14) fn GetCustomAttributes__cordl_bool0(inherit: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>> = "GetCustomAttributes";
            static fn GetExecutingAssembly() -> __il::Gc<crate::System::Reflection::Assembly>;
            inst fn GetFlags() -> crate::System::Reflection::AssemblyNameFlags;
            virtual(2) fn GetHashCode() -> i32;
            virtual(25) fn GetManifestResourceInfo(resourceName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Reflection::ManifestResourceInfo>;
            virtual(24) fn GetManifestResourceNames() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            virtual(16) fn GetManifestResourceStream_Il2CppString0(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::IO::Stream> = "GetManifestResourceStream";
            inst fn GetManifestResourceStream_Il2CppString_ByRefMut__cordl_bool2(name: __il::Gc<__il::Il2CppString>, stackMark: __il::ByRefMut<crate::System::Threading::StackCrawlMark>, skipSecurityCheck: bool) -> __il::Gc<crate::System::IO::Stream> = "GetManifestResourceStream";
            inst fn GetManifestResourceStream_Type_Il2CppString__cordl_bool_ByRefMut1(_cordl_type: __il::Gc<crate::System::Type>, name: __il::Gc<__il::Il2CppString>, skipSecurityCheck: bool, stackMark: __il::ByRefMut<crate::System::Threading::StackCrawlMark>) -> __il::Gc<crate::System::IO::Stream> = "GetManifestResourceStream";
            virtual(28) fn GetModule(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Reflection::Module>;
            virtual(30) fn GetModules(getResourceModules: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::Module>>>;
            virtual(23) fn GetModulesInternal() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::Module>>>;
            virtual(22) fn GetName_1() -> __il::Gc<crate::System::Reflection::AssemblyName> = "GetName";
            virtual(21) fn GetName__cordl_bool0(copiedName: bool) -> __il::Gc<crate::System::Reflection::AssemblyName> = "GetName";
            virtual(12) fn GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn GetPublicKey() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(29) fn GetReferencedAssemblies_1() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::AssemblyName>>> = "GetReferencedAssemblies";
            static fn GetReferencedAssemblies_Assembly0(_cordl_module: __il::Gc<crate::System::Reflection::Assembly>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::AssemblyName>>> = "GetReferencedAssemblies";
            inst fn GetSimpleName() -> __il::Gc<__il::Il2CppString>;
            virtual(20) fn GetType_Il2CppString1(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Type> = "GetType";
            virtual(19) fn GetType__cordl_bool0(name: __il::Gc<__il::Il2CppString>, throwOnError: bool) -> __il::Gc<crate::System::Type> = "GetType";
            virtual(27) fn GetType__cordl_bool__cordl_bool2(name: __il::Gc<__il::Il2CppString>, throwOnError: bool, ignoreCase: bool) -> __il::Gc<crate::System::Type> = "GetType";
            virtual(18) fn GetTypes_1() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>> = "GetTypes";
            virtual(17) fn GetTypes__cordl_bool0(exportedOnly: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>> = "GetTypes";
            inst fn GetVersion() -> __il::Gc<crate::System::Version>;
            static fn InternalGetReferencedAssemblies(_cordl_module: __il::Gc<crate::System::Reflection::Assembly>) -> crate::System::IntPtr;
            inst fn InternalGetSatelliteAssembly(name: __il::Gc<__il::Il2CppString>, culture: __il::Gc<crate::System::Globalization::CultureInfo>, version: __il::Gc<crate::System::Version>, throwOnFileNotFound: bool, stackMark: __il::ByRefMut<crate::System::Threading::StackCrawlMark>) -> __il::Gc<crate::System::Reflection::RuntimeAssembly>;
            inst fn InternalGetType(_cordl_module: __il::Gc<crate::System::Reflection::Module>, name: __il::Gc<__il::Il2CppString>, throwOnError: bool, ignoreCase: bool) -> __il::Gc<crate::System::Type>;
            virtual(13) fn IsDefined(attributeType: __il::Gc<crate::System::Type>, inherit: bool) -> bool;
            static fn Load(assemblyString: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Reflection::Assembly>;
            static fn LoadFrom(assemblyFile: __il::Gc<__il::Il2CppString>, refOnly: bool, stackMark: __il::ByRefMut<crate::System::Threading::StackCrawlMark>) -> __il::Gc<crate::System::Reflection::Assembly>;
            static fn LoadWithPartialName_Evidence1(partialName: __il::Gc<__il::Il2CppString>, securityEvidence: __il::Gc<crate::System::Security::Policy::Evidence>) -> __il::Gc<crate::System::Reflection::Assembly> = "LoadWithPartialName";
            static fn LoadWithPartialName_Evidence__cordl_bool2(partialName: __il::Gc<__il::Il2CppString>, securityEvidence: __il::Gc<crate::System::Security::Policy::Evidence>, oldBehavior: bool) -> __il::Gc<crate::System::Reflection::Assembly> = "LoadWithPartialName";
            static fn LoadWithPartialName_Il2CppString0(partialName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Reflection::Assembly> = "LoadWithPartialName";
            ctor fn New();
            static fn ReflectionOnlyLoad(assemblyString: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Reflection::Assembly>;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
            virtual(8) fn get_CodeBase() -> __il::Gc<__il::Il2CppString>;
            virtual(9) fn get_FullName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_IsFullyTrusted() -> bool;
            virtual(11) fn get_Location() -> __il::Gc<__il::Il2CppString>;
            virtual(10) fn get_MonoAssembly() -> crate::System::IntPtr;
            virtual(26) fn get_ReflectionOnly() -> bool;
            static fn load_with_partial_name(name: __il::Gc<__il::Il2CppString>, e: __il::Gc<crate::System::Security::Policy::Evidence>) -> __il::Gc<crate::System::Reflection::Assembly>;
            static fn op_Equality(left: __il::Gc<crate::System::Reflection::Assembly>, right: __il::Gc<crate::System::Reflection::Assembly>) -> bool;
            static fn op_Inequality(left: __il::Gc<crate::System::Reflection::Assembly>, right: __il::Gc<crate::System::Reflection::Assembly>) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_System+Reflection+Assembly+ResolveEventHolder")]
cordl_type! {
    #[il2cpp("System.Reflection", "Assembly/ResolveEventHolder", feature = "System+Reflection+Assembly+ResolveEventHolder")]
    class Assembly_ResolveEventHolder: __il::Il2CppObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
