use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+TrackBindingTypeAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "TrackBindingTypeAttribute", feature = "UnityEngine+Timeline+TrackBindingTypeAttribute")]
    class TrackBindingTypeAttribute: crate::System::Attribute {
        fields {
            pub _cordl_type: __il::Gc<crate::System::Type>,
            pub flags: crate::UnityEngine::Timeline::TrackBindingFlags,
        }
        methods {
            ctor fn New_TrackBindingFlags1(_cordl_type: __il::Gc<crate::System::Type>, flags: crate::UnityEngine::Timeline::TrackBindingFlags);
            ctor fn New_Type0(_cordl_type: __il::Gc<crate::System::Type>);
            inst fn _ctor_TrackBindingFlags1(_cordl_type: __il::Gc<crate::System::Type>, flags: crate::UnityEngine::Timeline::TrackBindingFlags) = ".ctor";
            inst fn _ctor_Type0(_cordl_type: __il::Gc<crate::System::Type>) = ".ctor";
        }
    }
}
