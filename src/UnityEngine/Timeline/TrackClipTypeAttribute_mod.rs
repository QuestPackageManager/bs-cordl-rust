use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+TrackClipTypeAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "TrackClipTypeAttribute", feature = "UnityEngine+Timeline+TrackClipTypeAttribute")]
    class TrackClipTypeAttribute: crate::System::Attribute {
        fields {
            pub inspectedType: __il::Gc<crate::System::Type>,
            pub allowAutoCreate: bool,
        }
        methods {
            ctor fn New_Type0(clipClass: __il::Gc<crate::System::Type>);
            ctor fn New__cordl_bool1(clipClass: __il::Gc<crate::System::Type>, allowAutoCreate: bool);
            inst fn _ctor_Type0(clipClass: __il::Gc<crate::System::Type>) = ".ctor";
            inst fn _ctor__cordl_bool1(clipClass: __il::Gc<crate::System::Type>, allowAutoCreate: bool) = ".ctor";
        }
    }
}
