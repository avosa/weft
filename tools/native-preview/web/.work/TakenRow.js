import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, openBlock as _openBlock, createElementBlock as _createElementBlock, createCommentVNode as _createCommentVNode, createBlock as _createBlock, toDisplayString as _toDisplayString, createElementVNode as _createElementVNode } from "vue";
const _hoisted_1 = {
  class: "weft-taken-row weft-hstack",
  style: { gap: "var(--weft-space-xs)", height: "48px", width: "100%", "justify-content": "center" }
};
const _hoisted_2 = {
  key: 0,
  class: "weft-zstack",
  style: {
    width: "28px",
    flex: "none",
    height: "28px",
    background: "var(--weft-color-accentSubtle)",
    "border-radius": "var(--weft-radius-pill)"
  }
};
const _hoisted_3 = {
  class: "weft-vstack",
  style: { "align-items": "flex-start", gap: "var(--weft-space-none)" }
};
const _hoisted_4 = {
  class: "weft-text",
  style: { font: "var(--weft-type-callout)", color: "var(--weft-color-fg)", "--weft-line-limit": 2 }
};
const _hoisted_5 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-caption)",
    "font-weight": 600,
    color: "var(--weft-color-fgMuted)",
    "--weft-line-limit": 1
  }
};
const _hoisted_6 = ["aria-label"];
const _hoisted_7 = {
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
  __name: "TakenRow",
  props: {
    said: { type: String, required: true },
    by: { type: String, required: true },
    undoLabel: { type: String, required: true },
    byAgent: { type: Boolean, required: false, default: false }
  },
  emits: ["undo"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        props.byAgent ? (_openBlock(), _createElementBlock("div", _hoisted_2, [
          _createVNode(Icon, {
            name: "shield",
            tint: "var(--weft-color-accent)",
            size: 16
          })
        ])) : (_openBlock(), _createBlock(WeftPersonFace, {
          key: 1,
          name: props.by,
          size: 28
        }, null, 8, ["name"])),
        _createElementVNode("div", _hoisted_3, [
          _createElementVNode("span", _hoisted_4, _toDisplayString(props.said), 1),
          _createElementVNode("span", _hoisted_5, _toDisplayString(props.by), 1)
        ]),
        _cache[1] || (_cache[1] = _createElementVNode("div", { class: "weft-spacer" }, null, -1)),
        _createElementVNode("button", {
          class: "weft-button",
          type: "button",
          onClick: _cache[0] || (_cache[0] = ($event) => emit("undo")),
          "aria-label": props.undoLabel
        }, [
          _createElementVNode("div", _hoisted_7, [
            _createVNode(Icon, {
              name: "rotate",
              tint: "var(--weft-color-fg)",
              size: 13
            })
          ])
        ], 8, _hoisted_6)
      ]);
    };
  }
});
