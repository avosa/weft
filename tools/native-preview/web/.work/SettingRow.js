import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, normalizeStyle as _normalizeStyle, createElementVNode as _createElementVNode, toDisplayString as _toDisplayString, openBlock as _openBlock, createElementBlock as _createElementBlock, createCommentVNode as _createCommentVNode, renderSlot as _renderSlot } from "vue";
const _hoisted_1 = ["aria-label"];
const _hoisted_2 = {
  class: "weft-vstack",
  style: { gap: "var(--weft-space-none)", "align-items": "flex-start", flex: "1 1 0%", "min-width": "0" }
};
const _hoisted_3 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-callout)",
    "font-weight": 600,
    color: "var(--weft-color-fg)",
    "--weft-line-limit": 1
  }
};
const _hoisted_4 = {
  key: 0,
  class: "weft-text",
  style: { font: "var(--weft-type-caption)", color: "var(--weft-color-fgMuted)", "--weft-line-limit": 1 }
};
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "SettingRow",
  props: {
    title: { type: String, required: true },
    note: { type: String, required: true },
    mark: { type: String, required: true },
    tint: { type: null, required: false, default: "var(--weft-color-accent)" }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", {
        class: "weft-setting-row weft-hstack",
        style: {
          gap: "var(--weft-space-sm)",
          "padding-block": "var(--weft-space-sm)",
          width: "100%",
          "justify-content": "center"
        },
        "aria-label": props.title
      }, [
        _createElementVNode("div", {
          class: "weft-zstack",
          style: _normalizeStyle({
            width: "34px",
            flex: "none",
            height: "34px",
            background: props.tint,
            "border-radius": "var(--weft-radius-sm)"
          })
        }, [
          _createVNode(Icon, {
            name: props.mark,
            tint: "var(--weft-color-onAccent)",
            size: 13
          }, null, 8, ["name"])
        ], 4),
        _createElementVNode("div", _hoisted_2, [
          _createElementVNode("span", _hoisted_3, _toDisplayString(props.title), 1),
          !(props.note.length === 0) ? (_openBlock(), _createElementBlock("span", _hoisted_4, _toDisplayString(props.note), 1)) : _createCommentVNode("v-if", true)
        ]),
        _renderSlot(_ctx.$slots, "answer")
      ], 8, _hoisted_1);
    };
  }
});
