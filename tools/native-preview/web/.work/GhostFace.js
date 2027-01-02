import { defineComponent as _defineComponent } from "vue";
import { createElementVNode as _createElementVNode, openBlock as _openBlock, createElementBlock as _createElementBlock, createCommentVNode as _createCommentVNode, createBlock as _createBlock, createVNode as _createVNode } from "vue";
const _hoisted_1 = {
  class: "weft-ghost-face weft-hstack",
  style: {
    gap: "var(--weft-space-xs)",
    padding: "var(--weft-space-xs)",
    width: "216px",
    height: "68px",
    "border-radius": "var(--weft-radius-lg)",
    border: "1px dashed var(--weft-color-border)",
    "justify-content": "center"
  }
};
const _hoisted_2 = {
  key: 0,
  class: "weft-vstack",
  style: {
    width: "var(--weft-space-xl)",
    flex: "none",
    height: "var(--weft-space-xl)",
    "border-radius": "var(--weft-radius-pill)",
    border: "1px dashed var(--weft-color-border)",
    "justify-content": "center"
  }
};
import GhostLine from "./GhostLine.js";
import GhostMark from "./GhostMark.js";
export default _defineComponent({
  __name: "GhostFace",
  props: {
    mark: { type: String, required: false, default: "" }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        props.mark.length === 0 ? (_openBlock(), _createElementBlock("div", _hoisted_2, [..._cache[0] || (_cache[0] = [
          _createElementVNode("div", { class: "weft-spacer" }, null, -1)
        ])])) : (_openBlock(), _createBlock(GhostMark, {
          key: 1,
          mark: props.mark,
          size: "var(--weft-space-xl)"
        }, null, 8, ["mark"])),
        _createVNode(GhostLine, { share: 1 }),
        _cache[1] || (_cache[1] = _createElementVNode("div", {
          class: "weft-vstack",
          style: {
            width: "58px",
            flex: "none",
            height: "26px",
            "border-radius": "var(--weft-radius-pill)",
            border: "1px solid var(--weft-color-border)",
            "justify-content": "center"
          }
        }, [
          _createElementVNode("div", { class: "weft-spacer" })
        ], -1))
      ]);
    };
  }
});
