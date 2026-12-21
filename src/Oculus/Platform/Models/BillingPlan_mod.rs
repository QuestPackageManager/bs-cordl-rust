use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+BillingPlan")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "BillingPlan", feature = "Oculus+Platform+Models+BillingPlan")]
    class BillingPlan: __il::Il2CppObject {
        fields {
            pub PaidOffer: __il::Gc<crate::Oculus::Platform::Models::PaidOffer>,
            pub TrialOffersOptional: __il::Gc<crate::Oculus::Platform::Models::TrialOfferList>,
            pub TrialOffers: __il::Gc<crate::Oculus::Platform::Models::TrialOfferList>,
        }
        methods {
            ctor fn New(o: crate::System::IntPtr);
            inst fn _ctor(o: crate::System::IntPtr) = ".ctor";
        }
    }
}
