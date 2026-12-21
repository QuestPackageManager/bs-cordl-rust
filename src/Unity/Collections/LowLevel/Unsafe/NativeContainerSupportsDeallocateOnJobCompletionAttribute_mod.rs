use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+NativeContainerSupportsDeallocateOnJobCompletionAttribute"
)]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "NativeContainerSupportsDeallocateOnJobCompletionAttribute", feature = "Unity+Collections+LowLevel+Unsafe+NativeContainerSupportsDeallocateOnJobCompletionAttribute")]
    class NativeContainerSupportsDeallocateOnJobCompletionAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
