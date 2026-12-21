use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+Price")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "Price", feature = "Oculus+Platform+Models+Price")]
    class Price: __il::Il2CppObject {
        fields {
            pub AmountInHundredths: u32,
            pub Currency: __il::Gc<__il::Il2CppString>,
            pub Formatted: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(o: crate::System::IntPtr);
            inst fn _ctor(o: crate::System::IntPtr) = ".ctor";
        }
    }
}
