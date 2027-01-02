import { defineComponent as _defineComponent } from "vue";
import { toDisplayString as _toDisplayString, createElementVNode as _createElementVNode, createVNode as _createVNode, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = {
  class: "weft-profile-primer weft-vstack",
  style: { "align-items": "flex-start", gap: "var(--weft-space-lg)", width: "100%" }
};
const _hoisted_2 = {
  class: "weft-text",
  style: { font: "var(--weft-type-title)", color: "var(--weft-color-fg)" }
};
const _hoisted_3 = ["aria-label"];
const _hoisted_4 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-callout)",
    color: "var(--weft-color-onAccent)",
    width: "100%",
    height: "52px",
    background: "var(--weft-color-accent)",
    "border-radius": "var(--weft-radius-lg)",
    "text-align": "center",
    "align-content": "center"
  }
};
const _hoisted_5 = ["aria-label"];
const _hoisted_6 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-caption)",
    color: "var(--weft-color-fgMuted)",
    width: "100%",
    "text-align": "center"
  }
};
import PointRow from "./PointRow.js";
export default _defineComponent({
  __name: "ProfilePrimer",
  props: {
    said: { type: String, required: true },
    yoursName: { type: String, required: true },
    yoursSaid: { type: String, required: true },
    peopleName: { type: String, required: true },
    peopleSaid: { type: String, required: true },
    grantsName: { type: String, required: true },
    grantsSaid: { type: String, required: true },
    keepWord: { type: String, required: true },
    grantsWord: { type: String, required: true }
  },
  emits: ["keep", "grants"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        _createElementVNode("span", _hoisted_2, _toDisplayString(props.said), 1),
        _createVNode(PointRow, {
          mark: "shield",
          name: props.yoursName,
          said: props.yoursSaid
        }, null, 8, ["name", "said"]),
        _createVNode(PointRow, {
          mark: "users",
          name: props.peopleName,
          said: props.peopleSaid
        }, null, 8, ["name", "said"]),
        _createVNode(PointRow, {
          mark: "lock",
          name: props.grantsName,
          said: props.grantsSaid
        }, null, 8, ["name", "said"]),
        _createElementVNode("button", {
          class: "weft-button",
          type: "button",
          onClick: _cache[0] || (_cache[0] = ($event) => emit("keep")),
          style: { width: "100%" },
          "aria-label": props.keepWord
        }, [
          _createElementVNode("span", _hoisted_4, _toDisplayString(props.keepWord), 1)
        ], 8, _hoisted_3),
        _createElementVNode("button", {
          class: "weft-button",
          type: "button",
          onClick: _cache[1] || (_cache[1] = ($event) => emit("grants")),
          style: { width: "100%" },
          "aria-label": props.grantsWord
        }, [
          _createElementVNode("span", _hoisted_6, _toDisplayString(props.grantsWord), 1)
        ], 8, _hoisted_5)
      ]);
    };
  }
});
