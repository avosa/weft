import { defineComponent as _defineComponent } from "vue";
import { toDisplayString as _toDisplayString, createElementVNode as _createElementVNode, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = {
  class: "weft-passkey-row weft-hstack",
  style: { width: "100%", "justify-content": "center" }
};
const _hoisted_2 = {
  class: "weft-vstack",
  style: { "align-items": "flex-start", gap: "var(--weft-space-none)" }
};
const _hoisted_3 = {
  class: "weft-text",
  style: { font: "var(--weft-type-callout)", color: "var(--weft-color-fg)" }
};
const _hoisted_4 = {
  class: "weft-text",
  style: { font: "var(--weft-type-caption)", color: "var(--weft-color-fgMuted)" }
};
const _hoisted_5 = ["aria-label"];
const _hoisted_6 = {
  class: "weft-text",
  style: { font: "var(--weft-type-caption)", color: "var(--weft-color-danger)" }
};
export default _defineComponent({
  __name: "PasskeyRow",
  props: {
    said: { type: String, required: true },
    added: { type: String, required: true },
    word: { type: String, required: true }
  },
  emits: ["remove"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        _createElementVNode("div", _hoisted_2, [
          _createElementVNode("span", _hoisted_3, _toDisplayString(props.said), 1),
          _createElementVNode("span", _hoisted_4, _toDisplayString(props.added), 1)
        ]),
        _cache[1] || (_cache[1] = _createElementVNode("div", { class: "weft-spacer" }, null, -1)),
        _createElementVNode("button", {
          class: "weft-button",
          type: "button",
          onClick: _cache[0] || (_cache[0] = ($event) => emit("remove")),
          "aria-label": props.word
        }, [
          _createElementVNode("span", _hoisted_6, _toDisplayString(props.word), 1)
        ], 8, _hoisted_5)
      ]);
    };
  }
});
