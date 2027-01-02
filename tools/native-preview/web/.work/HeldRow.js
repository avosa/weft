import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, toDisplayString as _toDisplayString, createElementVNode as _createElementVNode, openBlock as _openBlock, createElementBlock as _createElementBlock, createCommentVNode as _createCommentVNode } from "vue";
const _hoisted_1 = {
  class: "weft-held-row weft-hstack",
  style: { gap: "var(--weft-space-xs)", height: "44px", width: "100%", "justify-content": "center" }
};
const _hoisted_2 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-callout)",
    "font-weight": 600,
    color: "var(--weft-color-fg)",
    "--weft-line-limit": 1
  }
};
const _hoisted_3 = {
  key: 0,
  class: "weft-text",
  style: { font: "var(--weft-type-footnote)", "font-weight": 700, color: "var(--weft-color-fgMuted)" }
};
const _hoisted_4 = ["aria-label"];
const _hoisted_5 = {
  class: "weft-zstack",
  style: {
    width: "32px",
    height: "32px",
    background: "var(--weft-color-surface2)",
    "border-radius": "var(--weft-radius-pill)"
  }
};
const WeftPersonFace = { name: "WeftPersonFace", render: () => null };
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "HeldRow",
  props: {
    name: { type: String, required: true },
    clock: { type: String, required: false, default: "" },
    undoLabel: { type: String, required: true }
  },
  emits: ["undo"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        _createVNode(WeftPersonFace, {
          name: props.name,
          size: 28
        }, null, 8, ["name"]),
        _createElementVNode("span", _hoisted_2, _toDisplayString(props.name), 1),
        _cache[1] || (_cache[1] = _createElementVNode("div", { class: "weft-spacer" }, null, -1)),
        !(props.clock.length === 0) ? (_openBlock(), _createElementBlock("span", _hoisted_3, _toDisplayString(props.clock), 1)) : _createCommentVNode("v-if", true),
        _createElementVNode("button", {
          class: "weft-button",
          type: "button",
          onClick: _cache[0] || (_cache[0] = ($event) => emit("undo")),
          "aria-label": props.undoLabel
        }, [
          _createElementVNode("div", _hoisted_5, [
            _createVNode(Icon, {
              name: "rotate",
              tint: "var(--weft-color-fg)",
              size: 13
            })
          ])
        ], 8, _hoisted_4)
      ]);
    };
  }
});
