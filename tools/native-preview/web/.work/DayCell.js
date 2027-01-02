import { defineComponent as _defineComponent } from "vue";
import { toDisplayString as _toDisplayString, normalizeStyle as _normalizeStyle, createElementVNode as _createElementVNode, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = ["aria-label"];
export default _defineComponent({
  __name: "DayCell",
  props: {
    day: { type: String, required: true },
    date: { type: String, required: true },
    on: { type: Boolean, required: false, default: false },
    gone: { type: Boolean, required: false, default: false },
    label: { type: String, required: true }
  },
  emits: ["tap"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("button", {
        class: "weft-day-cell weft-button",
        type: "button",
        onClick: _cache[0] || (_cache[0] = ($event) => emit("tap")),
        "aria-label": props.label
      }, [
        _createElementVNode("div", {
          class: "weft-vstack",
          style: _normalizeStyle({
            gap: "var(--weft-space-xxs)",
            width: "46px",
            "padding-block": "var(--weft-space-fine9)",
            opacity: props.gone ? 0.4 : 1,
            background: "var(--weft-color-surface2)",
            "border-radius": "var(--weft-radius-md)",
            border: `${1.5}px solid ${props.on ? "var(--weft-color-accent)" : "var(--weft-color-clear)"}`
          })
        }, [
          _createElementVNode("span", {
            class: "weft-text",
            style: _normalizeStyle({
              font: "var(--weft-type-micro)",
              "font-weight": 800,
              color: props.on ? "var(--weft-color-accent)" : "var(--weft-color-fgMuted)"
            })
          }, _toDisplayString(props.day), 5),
          _createElementVNode("span", {
            class: "weft-text",
            style: _normalizeStyle({
              font: "var(--weft-type-title)",
              "font-weight": 800,
              color: props.on ? "var(--weft-color-accent)" : "var(--weft-color-fg)"
            })
          }, _toDisplayString(props.date), 5)
        ], 4)
      ], 8, _hoisted_1);
    };
  }
});
