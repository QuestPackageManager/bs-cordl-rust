use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+DotnetExtension+Disposables+SingleDisposable")]
cordl_type! {
    #[il2cpp("BGLib.DotnetExtension.Disposables", "SingleDisposable", feature = "BGLib+DotnetExtension+Disposables+SingleDisposable")]
    class SingleDisposable: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _disposable: __il::Gc<crate::System::IDisposable>,
        }
        methods {
            inst fn Dispose();
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_disposable() -> __il::Gc<crate::System::IDisposable>;
            inst fn set_disposable(value: __il::Gc<crate::System::IDisposable>);
        }
    }
}
