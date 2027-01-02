import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, createElementVNode as _createElementVNode, toDisplayString as _toDisplayString, openBlock as _openBlock, createElementBlock as _createElementBlock, createCommentVNode as _createCommentVNode, unref as _unref } from "vue";
const _hoisted_1 = {
  key: 0,
  class: "weft-state-view weft-hstack",
  style: {
    gap: "var(--weft-space-md)",
    padding: "var(--weft-space-md)",
    background: "var(--weft-color-surface)",
    "border-radius": "var(--weft-radius-lg)",
    border: "1px solid var(--weft-color-border)",
    width: "100%",
    "justify-content": "center"
  }
};
const _hoisted_2 = {
  class: "weft-zstack",
  style: {
    width: "40px",
    flex: "none",
    height: "40px",
    background: "var(--weft-color-irisSoft)",
    "border-radius": "var(--weft-radius-md)"
  },
  "aria-hidden": "true"
};
const _hoisted_3 = {
  class: "weft-vstack",
  style: { "align-items": "flex-start", gap: "var(--weft-space-xxs)" }
};
const _hoisted_4 = {
  class: "weft-text",
  style: { font: "var(--weft-type-footnote)", color: "var(--weft-color-fg)" }
};
const _hoisted_5 = {
  key: 0,
  class: "weft-text",
  style: { font: "var(--weft-type-caption)", color: "var(--weft-color-fgMuted)" }
};
const _hoisted_6 = {
  key: 1,
  class: "weft-state-view weft-vstack",
  style: { gap: "var(--weft-space-md)", padding: "var(--weft-space-lg)", width: "100%" }
};
const _hoisted_7 = {
  key: 0,
  class: "weft-progress",
  viewBox: "0 0 24 24",
  role: "progressbar",
  style: { color: "var(--weft-color-accent)" }
};
const _hoisted_8 = {
  class: "weft-text",
  style: { font: "var(--weft-type-title)", color: "var(--weft-color-fg)", "text-align": "center" },
  role: "heading",
  "aria-level": "2"
};
const _hoisted_9 = {
  key: 1,
  class: "weft-text",
  style: {
    font: "var(--weft-type-footnote)",
    color: "var(--weft-color-fgMuted)",
    "text-align": "center",
    width: "100%",
    "max-width": "320px"
  }
};
const _hoisted_10 = ["aria-label"];
const _hoisted_11 = {
  class: "weft-text",
  style: { font: "var(--weft-type-callout)", color: "var(--weft-color-onAccent)" }
};
const _hoisted_12 = ["aria-label"];
const _hoisted_13 = {
  class: "weft-text",
  style: { font: "var(--weft-type-callout)", color: "var(--weft-color-fg)" }
};
import { t } from "./i18n.ts";
import StateMark from "./StateMark.js";
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "StateView",
  props: {
    title: { type: String, required: true },
    mark: { type: String, required: true },
    message: { type: [String, null], required: false },
    compact: { type: Boolean, required: false, default: false },
    actLabel: { type: [String, null], required: false },
    canRetry: { type: Boolean, required: false, default: false },
    smallMark: { type: Boolean, required: false, default: false },
    waiting: { type: Boolean, required: false, default: false }
  },
  emits: ["act", "retry"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return props.compact ? (_openBlock(), _createElementBlock("div", _hoisted_1, [
        _createElementVNode("div", _hoisted_2, [
          _createVNode(Icon, {
            name: props.mark
          }, null, 8, ["name"])
        ]),
        _createElementVNode("div", _hoisted_3, [
          _createElementVNode("span", _hoisted_4, _toDisplayString(props.title), 1),
          props.message !== undefined ? (_openBlock(), _createElementBlock("span", _hoisted_5, _toDisplayString(props.message ?? ""), 1)) : _createCommentVNode("v-if", true)
        ]),
        _cache[2] || (_cache[2] = _createElementVNode("div", { class: "weft-spacer" }, null, -1))
      ])) : (_openBlock(), _createElementBlock("div", _hoisted_6, [
        _createVNode(StateMark, {
          name: props.mark,
          small: props.smallMark
        }, null, 8, ["name", "small"]),
        props.waiting ? (_openBlock(), _createElementBlock("svg", _hoisted_7, [..._cache[3] || (_cache[3] = [
          _createElementVNode("circle", {
            cx: "12",
            cy: "12",
            r: "10",
            fill: "none",
            stroke: "currentColor",
            "stroke-width": "2",
            "stroke-linecap": "round",
            "stroke-dasharray": "47.1 15.7",
            "vector-effect": "non-scaling-stroke"
          }, null, -1)
        ])])) : _createCommentVNode("v-if", true),
        _createElementVNode("span", _hoisted_8, _toDisplayString(props.title), 1),
        props.message !== undefined ? (_openBlock(), _createElementBlock("span", _hoisted_9, _toDisplayString(props.message ?? ""), 1)) : _createCommentVNode("v-if", true),
        props.actLabel !== undefined ? (_openBlock(), _createElementBlock("button", {
          key: 2,
          class: "weft-button",
          type: "button",
          onClick: _cache[0] || (_cache[0] = ($event) => emit("act")),
          style: {
            padding: "var(--weft-space-md)",
            background: "var(--weft-color-accent)",
            "border-radius": "var(--weft-radius-pill)"
          },
          "aria-label": props.actLabel ?? ""
        }, [
          _createElementVNode("span", _hoisted_11, _toDisplayString(props.actLabel ?? ""), 1)
        ], 8, _hoisted_10)) : _createCommentVNode("v-if", true),
        props.canRetry ? (_openBlock(), _createElementBlock("button", {
          key: 3,
          class: "weft-button",
          type: "button",
          onClick: _cache[1] || (_cache[1] = ($event) => emit("retry")),
          style: {
            padding: "var(--weft-space-sm)",
            background: "var(--weft-color-surface)",
            "border-radius": "var(--weft-radius-pill)",
            border: "1px solid var(--weft-color-border)",
            width: "100%",
            "max-width": "220px"
          },
          "aria-label": _unref(t)("feed.try.again")
        }, [
          _createElementVNode("span", _hoisted_13, _toDisplayString(_unref(t)("feed.try.again")), 1)
        ], 8, _hoisted_12)) : _createCommentVNode("v-if", true)
      ]));
    };
  }
});
