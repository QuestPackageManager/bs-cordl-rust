use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Microsoft+CSharp+CSharpCodeProvider")]
cordl_type! {
    #[il2cpp("Microsoft.CSharp", "CSharpCodeProvider", feature = "Microsoft+CSharp+CSharpCodeProvider")]
    class CSharpCodeProvider: crate::Microsoft::CSharp::CodeDomProvider {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
