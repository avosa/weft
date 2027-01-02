import { defineComponent as _defineComponent } from "vue";
import { openBlock as _openBlock, createBlock as _createBlock, createCommentVNode as _createCommentVNode, createVNode as _createVNode, createElementVNode as _createElementVNode, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = {
  class: "weft-ghost-disc weft-hstack",
  style: {
    gap: "var(--weft-space-sm)",
    padding: "var(--weft-space-sm)",
    width: "214px",
    height: "64px",
    "border-radius": "var(--weft-radius-lg)",
    border: "1px dashed var(--weft-color-border)",
    "justify-content": "center"
  }
};
const _hoisted_2 = {
  class: "weft-vstack",
  style: { "align-items": "flex-start", gap: "var(--weft-space-xs)" }
};
import GhostLine from "./GhostLine.js";
import GhostMark from "./GhostMark.js";
import GhostRing from "./GhostRing.js";
export default _defineComponent({
  __name: "GhostDisc",
  props: {
    mark: { type: String, required: false, default: "" }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        props.mark.length === 0 ? (_openBlock(), _createBlock(GhostRing, { key: 0 })) : (_openBlock(), _createBlock(GhostMark, {
          key: 1,
          mark: props.mark,
          size: "var(--weft-space-xl)"
        }, null, 8, ["mark"])),
        _createElementVNode("div", _hoisted_2, [
          _createVNode(GhostLine, { share: 1 }),
          _createVNode(GhostLine, { share: 0.6 })
        ])
      ]);
    };
  }
});
