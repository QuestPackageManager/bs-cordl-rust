use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+InteropServices+DllImportAttribute")]
cordl_type! {
    #[il2cpp("System.Runtime.InteropServices", "DllImportAttribute", feature = "System+Runtime+InteropServices+DllImportAttribute")]
    class DllImportAttribute: crate::System::Attribute {
        fields {
            pub _val: __il::Gc<__il::Il2CppString>,
            pub EntryPoint: __il::Gc<__il::Il2CppString>,
            pub CharSet: crate::System::Runtime::InteropServices::CharSet,
            pub SetLastError: bool,
            pub ExactSpelling: bool,
            pub PreserveSig: bool,
            pub CallingConvention: crate::System::Runtime::InteropServices::CallingConvention,
            pub BestFitMapping: bool,
            pub ThrowOnUnmappableChar: bool,
        }
        methods {
            static fn GetCustomAttribute(method: __il::Gc<crate::System::Reflection::RuntimeMethodInfo>) -> __il::Gc<crate::System::Attribute>;
            static fn IsDefined(method: __il::Gc<crate::System::Reflection::RuntimeMethodInfo>) -> bool;
            ctor fn New_Il2CppString1(dllName: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString_CharSet__cordl_bool__cordl_bool__cordl_bool_CallingConvention__cordl_bool__cordl_bool0(dllName: __il::Gc<__il::Il2CppString>, entryPoint: __il::Gc<__il::Il2CppString>, charSet: crate::System::Runtime::InteropServices::CharSet, exactSpelling: bool, setLastError: bool, preserveSig: bool, callingConvention: crate::System::Runtime::InteropServices::CallingConvention, bestFitMapping: bool, throwOnUnmappableChar: bool);
            inst fn _ctor_Il2CppString1(dllName: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_CharSet__cordl_bool__cordl_bool__cordl_bool_CallingConvention__cordl_bool__cordl_bool0(dllName: __il::Gc<__il::Il2CppString>, entryPoint: __il::Gc<__il::Il2CppString>, charSet: crate::System::Runtime::InteropServices::CharSet, exactSpelling: bool, setLastError: bool, preserveSig: bool, callingConvention: crate::System::Runtime::InteropServices::CallingConvention, bestFitMapping: bool, throwOnUnmappableChar: bool) = ".ctor";
            inst fn get_Value() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
