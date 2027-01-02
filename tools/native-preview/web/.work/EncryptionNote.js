import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, toDisplayString as _toDisplayString, createElementVNode as _createElementVNode, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = ["aria-label"];
const _hoisted_2 = {
  class: "weft-hstack",
  style: {
    "align-items": "flex-start",
    gap: "var(--weft-space-sm)",
    padding: "var(--weft-space-md)",
    width: "100%",
    "max-width": "320px",
    background: "var(--weft-color-accentSubtle)",
    "border-radius": "var(--weft-radius-md)",
    "justify-content": "center"
  }
};
const _hoisted_3 = {
  class: "weft-text",
  style: { font: "var(--weft-type-caption)", color: "var(--weft-color-fgMuted)" }
};
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "EncryptionNote",
  props: {
    said: { type: String, required: true }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", {
        class: "weft-encryption-note weft-vstack",
        style: {
          gap: "var(--weft-space-none)",
          "padding-top": "var(--weft-space-xl)",
          "padding-inline": "var(--weft-space-lg)",
          width: "100%"
        },
        "aria-label": props.said,
        role: "group"
      }, [
        _createElementVNode("div", _hoisted_2, [
          _createVNode(Icon, {
            name: "lock",
            tint: "var(--weft-color-accent)",
            size: 13
          }),
          _createElementVNode("span", _hoisted_3, _toDisplayString(props.said), 1)
        ])
      ], 8, _hoisted_1);
    };
  }
});
