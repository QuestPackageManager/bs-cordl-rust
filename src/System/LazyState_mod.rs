use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+LazyState")]
cordl_type! {
    #[il2cpp("System", "LazyState")]
    enum LazyState: i32 {
        ExecutionAndPublicationException = 9i32,
        ExecutionAndPublicationViaConstructor = 7i32,
        ExecutionAndPublicationViaFactory = 8i32,
        NoneException = 2i32,
        NoneViaConstructor = 0i32,
        NoneViaFactory = 1i32,
        PublicationOnlyException = 6i32,
        PublicationOnlyViaConstructor = 3i32,
        PublicationOnlyViaFactory = 4i32,
        PublicationOnlyWait = 5i32,
    }
}
