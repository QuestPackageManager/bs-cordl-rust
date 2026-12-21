use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+LivestreamingVideoStats")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "LivestreamingVideoStats", feature = "Oculus+Platform+Models+LivestreamingVideoStats")]
    class LivestreamingVideoStats: __il::Il2CppObject {
        fields {
            pub CommentCount: i32,
            pub ReactionCount: i32,
            pub TotalViews: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(o: crate::System::IntPtr);
            inst fn _ctor(o: crate::System::IntPtr) = ".ctor";
        }
    }
}
