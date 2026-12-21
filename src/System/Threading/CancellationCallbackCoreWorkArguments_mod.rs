use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+CancellationCallbackCoreWorkArguments")]
cordl_type! {
    #[il2cpp("System.Threading", "CancellationCallbackCoreWorkArguments", feature = "System+Threading+CancellationCallbackCoreWorkArguments")]
    struct CancellationCallbackCoreWorkArguments {
        fields {
            pub _currArrayFragment: __il::Gc<crate::System::Threading::SparselyPopulatedArrayFragment_1<__il::Gc<crate::System::Threading::CancellationCallbackInfo>>>,
            pub _currArrayIndex: i32,
        }
        methods {
            inst fn _ctor(currArrayFragment: __il::Gc<crate::System::Threading::SparselyPopulatedArrayFragment_1<__il::Gc<crate::System::Threading::CancellationCallbackInfo>>>, currArrayIndex: i32) = ".ctor";
        }
    }
}
