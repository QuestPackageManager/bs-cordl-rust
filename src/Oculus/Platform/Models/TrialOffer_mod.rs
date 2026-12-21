use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+TrialOffer")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "TrialOffer", feature = "Oculus+Platform+Models+TrialOffer")]
    class TrialOffer: __il::Il2CppObject {
        fields {
            pub MaxTermCount: i32,
            pub Price: __il::Gc<crate::Oculus::Platform::Models::Price>,
            pub TrialTerm: crate::Oculus::Platform::OfferTerm,
            pub TrialType: crate::Oculus::Platform::OfferType,
        }
        methods {
            ctor fn New(o: crate::System::IntPtr);
            inst fn _ctor(o: crate::System::IntPtr) = ".ctor";
        }
    }
}
