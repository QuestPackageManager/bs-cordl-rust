use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Tayx+Graphy+Graph+G_Graph")]
cordl_type! {
    #[il2cpp("Tayx.Graphy.Graph", "G_Graph", feature = "Tayx+Graphy+Graph+G_Graph")]
    class G_Graph: crate::UnityEngine::MonoBehaviour, contract = G_Graph_Methods, marker = UnityObject {
        methods {
            abstract(5) fn CreatePoints();
            ctor fn New();
            abstract(4) fn UpdateGraph();
            inst fn _ctor() = ".ctor";
        }
    }
}
