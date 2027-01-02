import { defineComponent as _defineComponent } from "vue";
import { toDisplayString as _toDisplayString, createElementVNode as _createElementVNode, normalizeStyle as _normalizeStyle, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = {
  class: "weft-week-day-cell weft-vstack",
  style: { gap: "var(--weft-space-fine7)", width: "100%" },
  role: "group"
};
const _hoisted_2 = {
  class: "weft-text",
  style: { font: "var(--weft-type-callout)", "font-weight": 400, color: "var(--weft-color-fgMuted)" }
};
export default _defineComponent({
  __name: "WeekDayCell",
  props: {
    letter: { type: String, required: true },
    text: { type: String, required: false, default: "" },
    kind: { type: String, required: false, default: "empty" }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        _createElementVNode("span", _hoisted_2, _toDisplayString(props.letter), 1),
        _createElementVNode("span", {
          class: "weft-text",
          style: _normalizeStyle({
            font: "var(--weft-type-callout)",
            "font-weight": 700,
            color: props.kind === "up" ? "var(--weft-color-ink)" : "var(--weft-color-fg)",
            width: "100%",
            height: "62px",
            flex: "none",
            background: props.kind === "up" ? "var(--weft-color-lime)" : props.kind === "none" ? "var(--weft-color-onMediaHairline)" : props.kind === "empty" ? "var(--weft-color-clear)" : "var(--weft-color-irisWash)",
            "border-radius": "var(--weft-radius-bubble)",
            border: `${1}px solid ${props.kind === "empty" ? "var(--weft-color-borderStrong)" : "var(--weft-color-clear)"}`,
            "text-align": "center",
            "align-content": "center"
          })
        }, _toDisplayString(props.text), 5)
      ]);
    };
  }
});
