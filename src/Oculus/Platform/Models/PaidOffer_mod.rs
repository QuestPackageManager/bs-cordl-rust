use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+PaidOffer")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "PaidOffer", feature = "Oculus+Platform+Models+PaidOffer")]
    class PaidOffer: __il::Il2CppObject {
        fields {
            pub Price: __il::Gc<crate::Oculus::Platform::Models::Price>,
            pub SubscriptionTerm: crate::Oculus::Platform::OfferTerm,
        }
        methods {
            ctor fn New(o: crate::System::IntPtr);
            inst fn _ctor(o: crate::System::IntPtr) = ".ctor";
        }
    }
}
