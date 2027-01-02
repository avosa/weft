import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, normalizeStyle as _normalizeStyle, createElementVNode as _createElementVNode, toDisplayString as _toDisplayString, openBlock as _openBlock, createElementBlock as _createElementBlock, createCommentVNode as _createCommentVNode, renderSlot as _renderSlot } from "vue";
const _hoisted_1 = {
  class: "weft-sheet-row weft-hstack",
  style: {
    gap: "var(--weft-space-sm)",
    padding: "var(--weft-space-xs)",
    width: "100%",
    "justify-content": "center"
  }
};
const _hoisted_2 = {
  class: "weft-vstack",
  style: { "align-items": "flex-start", gap: "var(--weft-space-none)" }
};
const _hoisted_3 = {
  key: 0,
  class: "weft-text",
  style: { font: "var(--weft-type-caption)", color: "var(--weft-color-fgMuted)" }
};
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "SheetRow",
  props: {
    title: { type: String, required: true },
    detail: { type: [String, null], required: false },
    mark: { type: String, required: true },
    tint: { type: null, required: false, default: "var(--weft-color-irisDeep)" },
    ground: { type: null, required: false, default: "var(--weft-color-irisSoft)" },
    titleTint: { type: null, required: false, default: "var(--weft-color-fg)" }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        _createElementVNode("div", {
          class: "weft-zstack",
          style: _normalizeStyle({
            width: "44px",
            flex: "none",
            height: "44px",
            background: props.ground,
            "border-radius": "var(--weft-radius-md)"
          }),
          "aria-hidden": "true"
        }, [
          _createVNode(Icon, {
            name: props.mark,
            tint: props.tint,
            size: 13
          }, null, 8, ["name", "tint"])
        ], 4),
        _createElementVNode("div", _hoisted_2, [
          _createElementVNode("span", {
            class: "weft-text",
            style: _normalizeStyle({ font: "var(--weft-type-callout)", color: props.titleTint })
          }, _toDisplayString(props.title), 5),
          props.detail !== undefined ? (_openBlock(), _createElementBlock("span", _hoisted_3, _toDisplayString(props.detail ?? ""), 1)) : _createCommentVNode("v-if", true)
        ]),
        _cache[0] || (_cache[0] = _createElementVNode("div", { class: "weft-spacer" }, null, -1)),
        _renderSlot(_ctx.$slots, "default")
      ]);
    };
  }
});
