import { defineComponent as _defineComponent } from "vue";
import { openBlock as _openBlock, createBlock as _createBlock, createCommentVNode as _createCommentVNode, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = {
  class: "weft-ghost-tile weft-zstack",
  style: {
    width: "100%",
    "aspect-ratio": 0.6,
    "border-radius": "var(--weft-radius-md)",
    border: "1px dashed var(--weft-color-border)"
  }
};
import GhostMark from "./GhostMark.js";
export default _defineComponent({
  __name: "GhostTile",
  props: {
    mark: { type: String, required: false, default: "" }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        !(props.mark.length === 0) ? (_openBlock(), _createBlock(GhostMark, {
          key: 0,
          mark: props.mark,
          size: "var(--weft-space-xxl)"
        }, null, 8, ["mark"])) : _createCommentVNode("v-if", true)
      ]);
    };
  }
});
