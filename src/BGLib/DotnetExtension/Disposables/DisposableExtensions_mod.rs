use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+DotnetExtension+Disposables+DisposableExtensions")]
cordl_type! {
    #[il2cpp("BGLib.DotnetExtension.Disposables", "DisposableExtensions", feature = "BGLib+DotnetExtension+Disposables+DisposableExtensions")]
    class DisposableExtensions: __il::Il2CppObject {
        methods {
            static fn AddTo_CompositeDisposable0(disposable: __il::Gc<crate::System::IDisposable>, compositeDisposable: __il::Gc<crate::BGLib::DotnetExtension::Disposables::CompositeDisposable>) = "AddTo";
            static fn AddTo_ConcurrentCompositeDisposable1(disposable: __il::Gc<crate::System::IDisposable>, compositeDisposable: __il::Gc<crate::BGLib::DotnetExtension::Disposables::ConcurrentCompositeDisposable>) = "AddTo";
        }
    }
}
