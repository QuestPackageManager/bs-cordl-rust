use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+InteropServices+MarshalAsAttribute")]
cordl_type! {
    #[il2cpp("System.Runtime.InteropServices", "MarshalAsAttribute", feature = "System+Runtime+InteropServices+MarshalAsAttribute")]
    class MarshalAsAttribute: crate::System::Attribute {
        fields {
            pub MarshalCookie: __il::Gc<__il::Il2CppString>,
            pub MarshalType: __il::Gc<__il::Il2CppString>,
            pub MarshalTypeRef: __il::Gc<crate::System::Type>,
            pub SafeArrayUserDefinedSubType: __il::Gc<crate::System::Type>,
            pub utype: crate::System::Runtime::InteropServices::UnmanagedType,
            pub ArraySubType: crate::System::Runtime::InteropServices::UnmanagedType,
            pub SafeArraySubType: crate::System::Runtime::InteropServices::VarEnum,
            pub SizeConst: i32,
            pub IidParameterIndex: i32,
            pub SizeParamIndex: i16,
        }
        methods {
            inst fn Copy() -> __il::Gc<crate::System::Runtime::InteropServices::MarshalAsAttribute>;
            ctor fn New(unmanagedType: crate::System::Runtime::InteropServices::UnmanagedType);
            inst fn _ctor(unmanagedType: crate::System::Runtime::InteropServices::UnmanagedType) = ".ctor";
            inst fn get_Value() -> crate::System::Runtime::InteropServices::UnmanagedType;
        }
    }
}
