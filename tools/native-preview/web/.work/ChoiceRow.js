import { defineComponent as _defineComponent } from "vue";
import { openBlock as _openBlock, createBlock as _createBlock, createCommentVNode as _createCommentVNode, toDisplayString as _toDisplayString, createElementVNode as _createElementVNode, createElementBlock as _createElementBlock, createVNode as _createVNode, normalizeStyle as _normalizeStyle } from "vue";
const _hoisted_1 = ["aria-label"];
const _hoisted_2 = {
  class: "weft-vstack",
  style: { "align-items": "flex-start", gap: "var(--weft-space-none)" }
};
const _hoisted_3 = {
  class: "weft-text",
  style: { font: "var(--weft-type-callout)", color: "var(--weft-color-fg)" }
};
const _hoisted_4 = {
  key: 0,
  class: "weft-text",
  style: { font: "var(--weft-type-caption)", color: "var(--weft-color-fgSubtle)" }
};
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "ChoiceRow",
  props: {
    label: { type: String, required: true },
    picked: { type: Boolean, required: true },
    mark: { type: String, required: false, default: "" },
    note: { type: String, required: false, default: "" }
  },
  emits: ["pick"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("button", {
        class: "weft-choice-row weft-button",
        type: "button",
        onClick: _cache[0] || (_cache[0] = ($event) => emit("pick")),
        style: { width: "100%" },
        "aria-label": props.label
      }, [
        _createElementVNode("div", {
          class: "weft-hstack",
          style: _normalizeStyle({
            gap: "var(--weft-space-sm)",
            padding: "var(--weft-space-sm)",
            background: props.picked ? "var(--weft-color-irisSoft)" : "var(--weft-color-surface2)",
            "border-radius": "var(--weft-radius-md)",
            width: "100%",
            "justify-content": "center"
          })
        }, [
          !(props.mark.length === 0) ? (_openBlock(), _createBlock(Icon, {
            key: 0,
            name: props.mark,
            tint: "var(--weft-color-fg)"
          }, null, 8, ["name"])) : _createCommentVNode("v-if", true),
          _createElementVNode("div", _hoisted_2, [
            _createElementVNode("span", _hoisted_3, _toDisplayString(props.label), 1),
            !(props.note.length === 0) ? (_openBlock(), _createElementBlock("span", _hoisted_4, _toDisplayString(props.note), 1)) : _createCommentVNode("v-if", true)
          ]),
          _cache[1] || (_cache[1] = _createElementVNode("div", { class: "weft-spacer" }, null, -1)),
          _createVNode(Icon, {
            name: props.picked ? "check-circle" : "circle",
            tint: props.picked ? "var(--weft-color-accent)" : "var(--weft-color-fgSubtle)",
            size: 13
          }, null, 8, ["name", "tint"])
        ], 4)
      ], 8, _hoisted_1);
    };
  }
});
