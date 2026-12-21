use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+TextLib+BindingsMarshaller")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.Text", "TextLib/BindingsMarshaller", feature = "UnityEngine+TextCore+Text+TextLib+BindingsMarshaller")]
    class TextLib_BindingsMarshaller: __il::Il2CppObject {
        methods {
            static fn ConvertToNative(textLib: __il::Gc<__il::Il2CppObject>) -> crate::System::IntPtr;
        }
    }
}
