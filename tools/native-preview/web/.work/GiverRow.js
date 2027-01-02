import { defineComponent as _defineComponent } from "vue";
import { toDisplayString as _toDisplayString, normalizeStyle as _normalizeStyle, createElementVNode as _createElementVNode, createVNode as _createVNode, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = ["aria-label"];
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
  class: "weft-hstack",
  style: { gap: "var(--weft-space-xxs)" }
};
const _hoisted_4 = {
  class: "weft-text",
  style: { font: "var(--weft-type-callout)", "font-weight": 800, color: "var(--weft-color-fg)" }
};
const WeftCoinMark = { name: "WeftCoinMark", render: () => null };
const WeftPersonFace = { name: "WeftPersonFace", render: () => null };
export default _defineComponent({
  __name: "GiverRow",
  props: {
    place: { type: String, required: true },
    medal: { type: null, required: false, default: "var(--weft-color-clear)" },
    name: { type: String, required: true },
    coins: { type: String, required: true },
    mine: { type: Boolean, required: false, default: false },
    label: { type: String, required: true }
  },
  emits: ["open"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("button", {
        class: "weft-giver-row weft-button",
        type: "button",
        onClick: _cache[0] || (_cache[0] = ($event) => emit("open")),
        style: { width: "100%" },
        "aria-label": props.label
      }, [
        _createElementVNode("div", {
          class: "weft-hstack",
          style: _normalizeStyle({
            gap: "var(--weft-space-xs)",
            "padding-inline": "var(--weft-space-xxs)",
            height: "52px",
            background: props.mine ? "var(--weft-color-irisSoft)" : "var(--weft-color-clear)",
            "border-radius": "var(--weft-radius-sm)",
            width: "100%",
            "justify-content": "center"
          })
        }, [
          _createElementVNode("span", {
            class: "weft-text",
            style: _normalizeStyle({
              font: "var(--weft-type-caption)",
              "font-weight": 800,
              color: "var(--weft-color-onMedal)",
              width: "28px",
              flex: "none",
              height: "28px",
              background: props.medal,
              "border-radius": "var(--weft-radius-pill)",
              "text-align": "center",
              "align-content": "center"
            })
          }, _toDisplayString(props.place), 5),
          _createVNode(WeftPersonFace, {
            name: props.name,
            size: 36
          }, null, 8, ["name"]),
          _createElementVNode("span", _hoisted_2, _toDisplayString(props.name), 1),
          _cache[1] || (_cache[1] = _createElementVNode("div", { class: "weft-spacer" }, null, -1)),
          _createElementVNode("div", _hoisted_3, [
            _createVNode(WeftCoinMark),
            _createElementVNode("span", _hoisted_4, _toDisplayString(props.coins), 1)
          ])
        ], 4)
      ], 8, _hoisted_1);
    };
  }
});
