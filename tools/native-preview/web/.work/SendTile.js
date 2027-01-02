import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, openBlock as _openBlock, createElementBlock as _createElementBlock, createCommentVNode as _createCommentVNode, createElementVNode as _createElementVNode, toDisplayString as _toDisplayString } from "vue";
const _hoisted_1 = ["aria-label"];
const _hoisted_2 = {
  class: "weft-vstack",
  style: { gap: "var(--weft-space-xs)", width: "64px" }
};
const _hoisted_3 = {
  class: "weft-zstack",
  style: { "align-items": "flex-end", "justify-content": "flex-end" }
};
const _hoisted_4 = {
  key: 0,
  class: "weft-zstack",
  style: {
    width: "22px",
    height: "22px",
    background: "var(--weft-color-success)",
    "border-radius": "var(--weft-radius-pill)"
  }
};
const _hoisted_5 = {
  class: "weft-text",
  style: { font: "var(--weft-type-micro)", color: "var(--weft-color-fgMuted)", "--weft-line-limit": 1 }
};
const WeftAvatar = { name: "WeftAvatar", render: () => null };
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "SendTile",
  props: {
    name: { type: String, required: true },
    caption: { type: String, required: true },
    label: { type: String, required: true },
    photoUrl: { type: [String, null], required: false },
    sent: { type: Boolean, required: false, default: false }
  },
  emits: ["tap"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("button", {
        class: "weft-send-tile weft-button",
        type: "button",
        onClick: _cache[0] || (_cache[0] = ($event) => emit("tap")),
        "aria-label": props.label
      }, [
        _createElementVNode("div", _hoisted_2, [
          _createElementVNode("div", _hoisted_3, [
            _createVNode(WeftAvatar, {
              url: props.photoUrl,
              name: props.name,
              size: 56
            }, null, 8, ["url", "name"]),
            props.sent ? (_openBlock(), _createElementBlock("div", _hoisted_4, [
              _createVNode(Icon, {
                name: "check",
                tint: "var(--weft-color-onAccent)"
              })
            ])) : _createCommentVNode("v-if", true)
          ]),
          _createElementVNode("span", _hoisted_5, _toDisplayString(props.caption), 1)
        ])
      ], 8, _hoisted_1);
    };
  }
});
