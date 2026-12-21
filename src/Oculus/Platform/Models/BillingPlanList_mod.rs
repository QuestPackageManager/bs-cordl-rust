use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+BillingPlanList")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "BillingPlanList", feature = "Oculus+Platform+Models+BillingPlanList")]
    class BillingPlanList: crate::Oculus::Platform::Models::DeserializableList_1<__il::Gc<crate::Oculus::Platform::Models::BillingPlan>> {
        methods {
            ctor fn New(a: crate::System::IntPtr);
            inst fn _ctor(a: crate::System::IntPtr) = ".ctor";
        }
    }
}
