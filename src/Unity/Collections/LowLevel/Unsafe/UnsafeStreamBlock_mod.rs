use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+UnsafeStreamBlock")]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "UnsafeStreamBlock", feature = "Unity+Collections+LowLevel+Unsafe+UnsafeStreamBlock")]
    struct UnsafeStreamBlock {
        fields {
            pub Next: __il::Gc<__il::Il2CppObject>,
            pub Data: crate::Unity::Collections::LowLevel::Unsafe::UnsafeStreamBlock__Data_e__FixedBuffer,
        }
        types {
            #[cfg(feature = "Unity+Collections+LowLevel+Unsafe+UnsafeStreamBlock+_Data_e__FixedBuffer")]
            pub _Data_e__FixedBuffer = crate::Unity::Collections::LowLevel::Unsafe::UnsafeStreamBlock__Data_e__FixedBuffer;
        }
    }
}
#[cfg(
    feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+UnsafeStreamBlock+_Data_e__FixedBuffer"
)]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "UnsafeStreamBlock/<Data>e__FixedBuffer", feature = "Unity+Collections+LowLevel+Unsafe+UnsafeStreamBlock+_Data_e__FixedBuffer")]
    struct UnsafeStreamBlock__Data_e__FixedBuffer {
        fields {
            pub FixedElementField: u8,
        }
    }
}
