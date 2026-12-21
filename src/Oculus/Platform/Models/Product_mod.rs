use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+Product")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "Product", feature = "Oculus+Platform+Models+Product")]
    class Product: __il::Il2CppObject {
        fields {
            pub BillingPlansOptional: __il::Gc<crate::Oculus::Platform::Models::BillingPlanList>,
            pub BillingPlans: __il::Gc<crate::Oculus::Platform::Models::BillingPlanList>,
            pub ContentRatingOptional: __il::Gc<crate::Oculus::Platform::Models::ContentRating>,
            pub ContentRating: __il::Gc<crate::Oculus::Platform::Models::ContentRating>,
            pub CoverUrl: __il::Gc<__il::Il2CppString>,
            pub Description: __il::Gc<__il::Il2CppString>,
            pub FormattedPrice: __il::Gc<__il::Il2CppString>,
            pub IconUrl: __il::Gc<__il::Il2CppString>,
            pub Name: __il::Gc<__il::Il2CppString>,
            pub Price: __il::Gc<crate::Oculus::Platform::Models::Price>,
            pub ShortDescription: __il::Gc<__il::Il2CppString>,
            pub Sku: __il::Gc<__il::Il2CppString>,
            pub Type: crate::Oculus::Platform::ProductType,
        }
        methods {
            ctor fn New(o: crate::System::IntPtr);
            inst fn _ctor(o: crate::System::IntPtr) = ".ctor";
        }
    }
}
