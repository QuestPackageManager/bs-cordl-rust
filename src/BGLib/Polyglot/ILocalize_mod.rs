use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+Polyglot+ILocalize")]
cordl_type! {
    #[il2cpp("BGLib.Polyglot", "ILocalize", feature = "BGLib+Polyglot+ILocalize")]
    interface ILocalize, contract = ILocalize_Methods {
        methods {
            virtual(0) fn OnLocalize(localization: __il::Gc<crate::BGLib::Polyglot::LocalizationModel>);
        }
    }
}
