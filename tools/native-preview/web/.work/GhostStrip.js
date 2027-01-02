import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = {
  class: "weft-ghost-strip weft-zstack",
  style: {
    width: "100%",
    height: "66px",
    "border-radius": "var(--weft-radius-lg)",
    border: "1px dashed var(--weft-color-border)"
  },
  "aria-hidden": "true"
};
import GhostMark from "./GhostMark.js";
export default _defineComponent({
  __name: "GhostStrip",
  props: {
    mark: { type: String, required: true }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        _createVNode(GhostMark, {
          mark: props.mark,
          size: "var(--weft-space-xl)"
        }, null, 8, ["mark"])
      ]);
    };
  }
});
