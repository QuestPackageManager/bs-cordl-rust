use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Playables+IDataPlayer")]
cordl_type! {
    #[il2cpp("UnityEngine.Playables", "IDataPlayer", feature = "UnityEngine+Playables+IDataPlayer")]
    interface IDataPlayer, contract = IDataPlayer_Methods {
        methods {
            virtual(0) fn Bind(output: crate::UnityEngine::Playables::DataPlayableOutput);
            virtual(1) fn Release(output: crate::UnityEngine::Playables::DataPlayableOutput);
        }
    }
}
