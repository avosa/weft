import { defineComponent as _defineComponent } from "vue";
import { createElementVNode as _createElementVNode, openBlock as _openBlock, createElementBlock as _createElementBlock, createCommentVNode as _createCommentVNode, toDisplayString as _toDisplayString, renderSlot as _renderSlot } from "vue";
const _hoisted_1 = ["aria-label"];
const _hoisted_2 = {
  class: "weft-zstack",
  style: { width: "88px", height: "88px" }
};
const _hoisted_3 = {
  key: 0,
  class: "weft-zstack",
  style: {
    width: "88px",
    height: "88px",
    background: "var(--weft-color-accentSubtle)",
    "border-radius": "var(--weft-radius-xl)",
    transform: "translate(-10px, -6px) rotate(-9deg)"
  }
};
const _hoisted_4 = {
  key: 1,
  class: "weft-zstack",
  style: {
    width: "88px",
    height: "88px",
    background: "var(--weft-color-accentHover)",
    "border-radius": "var(--weft-radius-xl)",
    transform: "translate(-5px, -3px) rotate(-4.5deg)"
  }
};
const _hoisted_5 = {
  key: 2,
  class: "weft-vstack",
  style: {
    gap: "var(--weft-space-none)",
    width: "88px",
    height: "88px",
    background: "var(--weft-color-accent)",
    "border-radius": "var(--weft-radius-xl)",
    "box-shadow": "0 8px 11px var(--weft-color-accentGlow)",
    "justify-content": "center"
  }
};
const _hoisted_6 = {
  class: "weft-text",
  style: { font: "var(--weft-type-title)", "font-weight": 700, color: "var(--weft-color-onAccent)" }
};
const _hoisted_7 = {
  class: "weft-text",
  style: { font: "var(--weft-type-caption)", "font-weight": 500, color: "var(--weft-color-onAccent)" }
};
const _hoisted_8 = {
  class: "weft-hstack",
  style: { gap: "var(--weft-space-xxs)", "padding-top": "var(--weft-space-xxs)" }
};
const _hoisted_9 = {
  class: "weft-text",
  style: { font: "var(--weft-type-caption)", "font-weight": 800, color: "var(--weft-color-onAccent)" }
};
const _hoisted_10 = {
  key: 3,
  class: "weft-vstack",
  style: {
    gap: "var(--weft-space-none)",
    width: "88px",
    height: "88px",
    background: "var(--weft-color-accent)",
    "border-radius": "var(--weft-radius-xl)",
    "box-shadow": "0 8px 11px var(--weft-color-accentGlow)",
    "justify-content": "center"
  }
};
const _hoisted_11 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-caption)",
    "font-weight": 700,
    "letter-spacing": "1.2px",
    color: "var(--weft-color-onAccent)"
  }
};
const _hoisted_12 = {
  class: "weft-text",
  style: { font: "var(--weft-type-title)", "font-weight": 700, color: "var(--weft-color-onAccent)" }
};
const _hoisted_13 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-caption)",
    "font-weight": 500,
    color: "var(--weft-color-onAccent)",
    "padding-top": "var(--weft-space-xxs)"
  }
};
const _hoisted_14 = {
  key: 4,
  class: "weft-zstack",
  style: {
    width: "8px",
    height: "8px",
    background: "var(--weft-color-coralSoft)",
    "border-radius": "var(--weft-radius-pill)",
    transform: "translate(31px, -31px)"
  }
};
export default _defineComponent({
  __name: "LivesTile",
  props: {
    count: { type: String, required: false, default: "" },
    countLabel: { type: String, required: false, default: "" },
    moreLabel: { type: String, required: false, default: "" },
    month: { type: String, required: false, default: "" },
    day: { type: String, required: false, default: "" },
    time: { type: String, required: false, default: "" },
    several: { type: Boolean, required: false, default: false },
    coming: { type: Boolean, required: false, default: false },
    label: { type: String, required: true }
  },
  emits: ["tap"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("button", {
        class: "weft-lives-tile weft-button",
        type: "button",
        onClick: _cache[0] || (_cache[0] = ($event) => emit("tap")),
        "aria-label": props.label
      }, [
        _createElementVNode("div", _hoisted_2, [
          props.several ? (_openBlock(), _createElementBlock("div", _hoisted_3, [..._cache[1] || (_cache[1] = [
            _createElementVNode("div", { class: "weft-spacer" }, null, -1)
          ])])) : _createCommentVNode("v-if", true),
          props.several ? (_openBlock(), _createElementBlock("div", _hoisted_4, [..._cache[2] || (_cache[2] = [
            _createElementVNode("div", { class: "weft-spacer" }, null, -1)
          ])])) : _createCommentVNode("v-if", true),
          props.several ? (_openBlock(), _createElementBlock("div", _hoisted_5, [
            _createElementVNode("span", _hoisted_6, _toDisplayString(props.count), 1),
            _createElementVNode("span", _hoisted_7, _toDisplayString(props.countLabel), 1),
            _createElementVNode("div", _hoisted_8, [
              _createElementVNode("span", _hoisted_9, _toDisplayString(props.moreLabel), 1),
              _renderSlot(_ctx.$slots, "more")
            ])
          ])) : (_openBlock(), _createElementBlock("div", _hoisted_10, [
            _createElementVNode("span", _hoisted_11, _toDisplayString(props.month), 1),
            _createElementVNode("span", _hoisted_12, _toDisplayString(props.day), 1),
            _createElementVNode("span", _hoisted_13, _toDisplayString(props.time), 1)
          ])),
          props.coming ? (_openBlock(), _createElementBlock("div", _hoisted_14, [..._cache[3] || (_cache[3] = [
            _createElementVNode("div", { class: "weft-spacer" }, null, -1)
          ])])) : _createCommentVNode("v-if", true)
        ])
      ], 8, _hoisted_1);
    };
  }
});
