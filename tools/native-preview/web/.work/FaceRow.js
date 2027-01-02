import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, toDisplayString as _toDisplayString, createElementVNode as _createElementVNode, openBlock as _openBlock, createElementBlock as _createElementBlock, createCommentVNode as _createCommentVNode, renderSlot as _renderSlot } from "vue";
const _hoisted_1 = {
  class: "weft-face-row weft-hstack",
  style: { gap: "var(--weft-space-sm)", width: "100%", "justify-content": "center" }
};
const _hoisted_2 = {
  class: "weft-vstack",
  style: { "align-items": "flex-start", gap: "var(--weft-space-none)" }
};
const _hoisted_3 = {
  class: "weft-text",
  style: { font: "var(--weft-type-callout)", color: "var(--weft-color-fg)", "--weft-line-limit": 1 }
};
const _hoisted_4 = {
  key: 0,
  class: "weft-text",
  style: { font: "var(--weft-type-caption)", color: "var(--weft-color-fgSubtle)", "--weft-line-limit": 1 }
};
const WeftAvatar = { name: "WeftAvatar", render: () => null };
export default _defineComponent({
  __name: "FaceRow",
  props: {
    photoUrl: { type: [String, null], required: false },
    name: { type: String, required: true },
    detail: { type: [String, null], required: false }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        _createVNode(WeftAvatar, {
          url: props.photoUrl,
          name: props.name
        }, null, 8, ["url", "name"]),
        _createElementVNode("div", _hoisted_2, [
          _createElementVNode("span", _hoisted_3, _toDisplayString(props.name), 1),
          props.detail !== undefined ? (_openBlock(), _createElementBlock("span", _hoisted_4, _toDisplayString(props.detail ?? ""), 1)) : _createCommentVNode("v-if", true)
        ]),
        _cache[0] || (_cache[0] = _createElementVNode("div", { class: "weft-spacer" }, null, -1)),
        _renderSlot(_ctx.$slots, "default")
      ]);
    };
  }
});
