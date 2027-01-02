import { defineComponent as _defineComponent } from "vue";
import { toDisplayString as _toDisplayString, normalizeStyle as _normalizeStyle, openBlock as _openBlock, createElementBlock as _createElementBlock, createCommentVNode as _createCommentVNode, createElementVNode as _createElementVNode, createVNode as _createVNode } from "vue";
const _hoisted_1 = ["aria-label"];
const _hoisted_2 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-caption)",
    "font-weight": 700,
    color: "var(--weft-color-onMedia)",
    "--weft-line-limit": 1
  }
};
const _hoisted_3 = ["aria-label"];
const _hoisted_4 = {
  class: "weft-zstack",
  style: {
    width: "15px",
    height: "15px",
    background: "var(--weft-color-iris)",
    "border-radius": "var(--weft-radius-pill)"
  }
};
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "SeatName",
  props: {
    name: { type: String, required: true },
    label: { type: String, required: true },
    level: { type: String, required: false, default: "" },
    member: { type: Boolean, required: false, default: false },
    follows: { type: Boolean, required: false, default: false },
    followLabel: { type: String, required: false, default: "" },
    small: { type: Boolean, required: false, default: false }
  },
  emits: ["open", "follow"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", {
        class: "weft-seat-name weft-hstack",
        style: _normalizeStyle({
          gap: "var(--weft-space-xxs)",
          "padding-inline": props.small ? 6 : 8,
          "padding-block": "var(--weft-space-fine3)"
        })
      }, [
        !(props.level.length === 0) ? (_openBlock(), _createElementBlock("span", {
          key: 0,
          class: "weft-text",
          style: _normalizeStyle({
            font: "var(--weft-type-micro)",
            "font-weight": 800,
            color: "var(--weft-color-onMedia)",
            "padding-inline": "var(--weft-space-fine5)",
            height: "15px",
            background: props.member ? "var(--weft-color-accent)" : "var(--weft-color-onMediaFaint)",
            "border-radius": "var(--weft-radius-pill)",
            "align-content": "center"
          })
        }, _toDisplayString(props.level), 5)) : _createCommentVNode("v-if", true),
        _createElementVNode("button", {
          class: "weft-button",
          type: "button",
          onClick: _cache[0] || (_cache[0] = ($event) => emit("open")),
          "aria-label": props.label
        }, [
          _createElementVNode("span", _hoisted_2, _toDisplayString(props.name), 1)
        ], 8, _hoisted_1),
        props.follows ? (_openBlock(), _createElementBlock("button", {
          key: 1,
          class: "weft-button",
          type: "button",
          onClick: _cache[1] || (_cache[1] = ($event) => emit("follow")),
          "aria-label": props.followLabel
        }, [
          _createElementVNode("div", _hoisted_4, [
            _createVNode(Icon, {
              name: "plus",
              tint: "var(--weft-color-onMedia)"
            })
          ])
        ], 8, _hoisted_3)) : _createCommentVNode("v-if", true)
      ], 4);
    };
  }
});
