import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, createElementVNode as _createElementVNode, toDisplayString as _toDisplayString, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = ["aria-label"];
const _hoisted_2 = {
  class: "weft-zstack",
  style: {
    width: "52px",
    height: "52px",
    flex: "none",
    background: "var(--weft-color-onMediaFaint)",
    "border-radius": "var(--weft-radius-pill)"
  }
};
const _hoisted_3 = {
  class: "weft-text",
  style: { font: "var(--weft-type-headline)", "font-weight": 700, color: "var(--weft-color-onMedia)" },
  role: "heading",
  "aria-level": "2"
};
const _hoisted_4 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-caption)",
    color: "var(--weft-color-onMediaMuted)",
    "text-align": "center",
    width: "100%",
    "max-width": "280px"
  }
};
const _hoisted_5 = ["aria-label"];
const _hoisted_6 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-callout)",
    "font-weight": 600,
    color: "var(--weft-color-ink)",
    "padding-inline": "var(--weft-space-lg)",
    height: "44px",
    background: "var(--weft-color-onMedia)",
    "border-radius": "var(--weft-radius-md)",
    "align-content": "center"
  }
};
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "SensitiveCover",
  props: {
    title: { type: String, required: true },
    reason: { type: String, required: true },
    revealLabel: { type: String, required: true }
  },
  emits: ["reveal"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", {
        class: "weft-sensitive-cover weft-vstack",
        style: {
          gap: "var(--weft-space-sm)",
          padding: "var(--weft-space-xl)",
          width: "100%",
          height: "100%",
          background: "var(--weft-color-ink)",
          "justify-content": "center"
        },
        "aria-label": props.title
      }, [
        _createElementVNode("div", _hoisted_2, [
          _createVNode(Icon, {
            name: "eye-off",
            tint: "var(--weft-color-onMedia)",
            size: 22
          })
        ]),
        _createElementVNode("span", _hoisted_3, _toDisplayString(props.title), 1),
        _createElementVNode("span", _hoisted_4, _toDisplayString(props.reason), 1),
        _createElementVNode("button", {
          class: "weft-button",
          type: "button",
          onClick: _cache[0] || (_cache[0] = ($event) => emit("reveal")),
          style: { "padding-top": "var(--weft-space-xs)" },
          "aria-label": props.revealLabel
        }, [
          _createElementVNode("span", _hoisted_6, _toDisplayString(props.revealLabel), 1)
        ], 8, _hoisted_5)
      ], 8, _hoisted_1);
    };
  }
});
