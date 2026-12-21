use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+SupportsChildTracksAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "SupportsChildTracksAttribute", feature = "UnityEngine+Timeline+SupportsChildTracksAttribute")]
    class SupportsChildTracksAttribute: crate::System::Attribute {
        fields {
            pub childType: __il::Gc<crate::System::Type>,
            pub levels: i32,
        }
        methods {
            ctor fn New(childType: __il::Gc<crate::System::Type>, levels: i32);
            inst fn _ctor(childType: __il::Gc<crate::System::Type>, levels: i32) = ".ctor";
        }
    }
}
