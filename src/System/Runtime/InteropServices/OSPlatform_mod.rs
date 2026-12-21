use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+InteropServices+OSPlatform")]
cordl_type! {
    #[il2cpp("System.Runtime.InteropServices", "OSPlatform", feature = "System+Runtime+InteropServices+OSPlatform")]
    struct OSPlatform {
        implements {
            crate::System::IEquatable_1<crate::System::Runtime::InteropServices::OSPlatform>,
        }
        fields {
            pub _osPlatform: __il::Gc<__il::Il2CppString>,
        }
        methods {
            static fn Create(osPlatform: __il::Gc<__il::Il2CppString>) -> crate::System::Runtime::InteropServices::OSPlatform;
            virtual(0) fn Equals_Il2CppObject2(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_Il2CppString1(other: __il::Gc<__il::Il2CppString>) -> bool = "Equals";
            inst fn Equals_OSPlatform0(other: crate::System::Runtime::InteropServices::OSPlatform) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(osPlatform: __il::Gc<__il::Il2CppString>) = ".ctor";
            static fn get_Linux() -> crate::System::Runtime::InteropServices::OSPlatform;
            static fn get_OSX() -> crate::System::Runtime::InteropServices::OSPlatform;
            static fn get_Windows() -> crate::System::Runtime::InteropServices::OSPlatform;
            static fn op_Equality(left: crate::System::Runtime::InteropServices::OSPlatform, right: crate::System::Runtime::InteropServices::OSPlatform) -> bool;
        }
    }
}
