import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, toDisplayString as _toDisplayString, createElementVNode as _createElementVNode, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = {
  class: "weft-keyboard-bar-row weft-hstack",
  style: {
    padding: "var(--weft-space-xs)",
    width: "100%",
    background: "var(--weft-color-surface)",
    "justify-content": "center"
  }
};
const _hoisted_2 = ["aria-label"];
const _hoisted_3 = {
  class: "weft-hstack",
  style: {
    gap: "var(--weft-space-xxs)",
    padding: "var(--weft-space-xs)",
    background: "var(--weft-color-irisSoft)",
    "border-radius": "var(--weft-radius-pill)"
  }
};
const _hoisted_4 = {
  class: "weft-text",
  style: { font: "var(--weft-type-label)", color: "var(--weft-color-irisDeep)" }
};
const _hoisted_5 = ["aria-label"];
const _hoisted_6 = {
  class: "weft-hstack",
  style: {
    padding: "var(--weft-space-xs)",
    background: "var(--weft-color-surface2)",
    "border-radius": "var(--weft-radius-pill)"
  }
};
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "KeyboardBarRow",
  props: {
    word: { type: String, required: true },
    mark: { type: String, required: false, default: "check" },
    hideLabel: { type: String, required: false, default: "" }
  },
  emits: ["finish", "hide"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        _createElementVNode("button", {
          class: "weft-button",
          type: "button",
          onClick: _cache[0] || (_cache[0] = ($event) => emit("finish")),
          "aria-label": props.word
        }, [
          _createElementVNode("div", _hoisted_3, [
            _createVNode(Icon, {
              name: props.mark,
              tint: "var(--weft-color-accent)",
              size: 13
            }, null, 8, ["name"]),
            _createElementVNode("span", _hoisted_4, _toDisplayString(props.word), 1)
          ])
        ], 8, _hoisted_2),
        _cache[2] || (_cache[2] = _createElementVNode("div", { class: "weft-spacer" }, null, -1)),
        _createElementVNode("button", {
          class: "weft-button",
          type: "button",
          onClick: _cache[1] || (_cache[1] = ($event) => emit("hide")),
          "aria-label": props.hideLabel
        }, [
          _createElementVNode("div", _hoisted_6, [
            _createVNode(Icon, {
              name: "keyboard-hide",
              tint: "var(--weft-color-fgMuted)",
              size: 13
            })
          ])
        ], 8, _hoisted_5)
      ]);
    };
  }
});
