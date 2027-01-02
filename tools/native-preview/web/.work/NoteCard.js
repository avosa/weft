import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, toDisplayString as _toDisplayString, createElementVNode as _createElementVNode, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = {
  class: "weft-note-card weft-hstack",
  style: {
    "align-items": "flex-start",
    gap: "var(--weft-space-fine14)",
    padding: "var(--weft-space-fine18)",
    width: "100%",
    background: "var(--weft-color-surface2)",
    "border-radius": "var(--weft-radius-xl)",
    border: "1px solid var(--weft-color-border)",
    "justify-content": "center"
  },
  role: "group"
};
const _hoisted_2 = {
  class: "weft-vstack",
  style: { "align-items": "flex-start", gap: "var(--weft-space-xxs)", flex: "1 1 0%", "min-width": "0" }
};
const _hoisted_3 = {
  class: "weft-text",
  style: { font: "var(--weft-type-headline)", "font-weight": 700, color: "var(--weft-color-fg)" }
};
const _hoisted_4 = {
  class: "weft-text",
  style: { font: "var(--weft-type-callout)", "font-weight": 400, color: "var(--weft-color-fgMuted)" }
};
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "NoteCard",
  props: {
    mark: { type: String, required: true },
    tint: { type: null, required: false, default: "var(--weft-color-irisPale)" },
    title: { type: String, required: true },
    text: { type: String, required: true }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        _createVNode(Icon, {
          name: props.mark,
          tint: props.tint,
          size: 28
        }, null, 8, ["name", "tint"]),
        _createElementVNode("div", _hoisted_2, [
          _createElementVNode("span", _hoisted_3, _toDisplayString(props.title), 1),
          _createElementVNode("span", _hoisted_4, _toDisplayString(props.text), 1)
        ])
      ]);
    };
  }
});
