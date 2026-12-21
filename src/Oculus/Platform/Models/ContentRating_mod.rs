use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+ContentRating")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "ContentRating", feature = "Oculus+Platform+Models+ContentRating")]
    class ContentRating: __il::Il2CppObject {
        fields {
            pub AgeRatingImageUri: __il::Gc<__il::Il2CppString>,
            pub AgeRatingText: __il::Gc<__il::Il2CppString>,
            pub Descriptors: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub InteractiveElements: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub RatingDefinitionUri: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(o: crate::System::IntPtr);
            inst fn _ctor(o: crate::System::IntPtr) = ".ctor";
        }
    }
}
