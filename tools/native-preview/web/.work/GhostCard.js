import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, createElementVNode as _createElementVNode, openBlock as _openBlock, createBlock as _createBlock, createCommentVNode as _createCommentVNode, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = {
  class: "weft-ghost-card weft-hstack",
  style: {
    gap: "var(--weft-space-sm)",
    padding: "var(--weft-space-sm)",
    width: "264px",
    height: "128px",
    "border-radius": "var(--weft-radius-xl)",
    border: "1px dashed var(--weft-color-border)",
    "justify-content": "center"
  }
};
const _hoisted_2 = {
  class: "weft-vstack",
  style: { "align-items": "flex-start", gap: "var(--weft-space-xs)" }
};
import GhostFan from "./GhostFan.js";
import GhostLine from "./GhostLine.js";
import GhostMark from "./GhostMark.js";
export default _defineComponent({
  __name: "GhostCard",
  props: {
    mark: { type: String, required: false, default: "" }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        _createVNode(GhostFan),
        _createElementVNode("div", _hoisted_2, [
          _createVNode(GhostLine, { share: 1 }),
          _createVNode(GhostLine, { share: 0.6 })
        ]),
        !(props.mark.length === 0) ? (_openBlock(), _createBlock(GhostMark, {
          key: 0,
          mark: props.mark,
          size: "var(--weft-space-xl)"
        }, null, 8, ["mark"])) : _createCommentVNode("v-if", true)
      ]);
    };
  }
});
