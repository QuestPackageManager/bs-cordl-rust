use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+DotnetExtension+Disposables+EmptyDisposable")]
cordl_type! {
    #[il2cpp("BGLib.DotnetExtension.Disposables", "EmptyDisposable", feature = "BGLib+DotnetExtension+Disposables+EmptyDisposable")]
    class EmptyDisposable: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        methods {
            inst fn Dispose();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
