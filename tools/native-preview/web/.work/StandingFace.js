import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = {
  class: "weft-standing-face weft-zstack",
  style: { width: "68px", height: "68px" }
};
import NameFace from "./NameFace.js";
const WeftFillRing = { name: "WeftFillRing", render: () => null };
export default _defineComponent({
  __name: "StandingFace",
  props: {
    name: { type: String, required: true },
    photoUrl: { type: [String, null], required: false },
    share: { type: Number, required: false, default: 0 },
    far: { type: Boolean, required: false, default: false }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        _createVNode(WeftFillRing, {
          share: props.share,
          tint: props.far ? "var(--weft-color-warning)" : "var(--weft-color-iris)",
          track: "var(--weft-color-surface2)",
          thickness: 4
        }, null, 8, ["share", "tint"]),
        _createVNode(NameFace, {
          url: props.photoUrl,
          name: props.name,
          size: 56
        }, null, 8, ["url", "name"])
      ]);
    };
  }
});
