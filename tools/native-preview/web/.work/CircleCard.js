import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, toDisplayString as _toDisplayString, createElementVNode as _createElementVNode, normalizeStyle as _normalizeStyle, openBlock as _openBlock, createBlock as _createBlock, createCommentVNode as _createCommentVNode, createElementBlock as _createElementBlock, Fragment as _Fragment } from "vue";
const _hoisted_1 = {
  class: "weft-circle-card weft-vstack",
  style: { "align-items": "flex-start", gap: "var(--weft-space-md)", width: "100%" }
};
const _hoisted_2 = {
  class: "weft-hstack",
  style: { gap: "var(--weft-space-sm)", width: "100%" }
};
const _hoisted_3 = {
  class: "weft-vstack",
  style: { "align-items": "flex-start", gap: "var(--weft-space-xxs)" }
};
const _hoisted_4 = {
  class: "weft-text",
  style: { font: "var(--weft-type-headline)", color: "var(--weft-color-fg)", "--weft-line-limit": 1 }
};
const _hoisted_5 = {
  key: 0,
  class: "weft-hstack",
  style: { gap: "var(--weft-space-xs)" }
};
const _hoisted_6 = {
  class: "weft-hstack",
  style: { gap: "var(--weft-space-lg)", width: "100%", "justify-content": "center" }
};
const _hoisted_7 = {
  key: 0,
  class: "weft-text",
  style: {
    font: "var(--weft-type-caption)",
    "font-weight": 600,
    color: "var(--weft-color-fgMuted)",
    "font-variant-numeric": "tabular-nums"
  }
};
const _hoisted_8 = ["aria-label"];
const _hoisted_9 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-callout)",
    "font-weight": 800,
    color: "var(--weft-color-onAccent)",
    "padding-inline": "var(--weft-space-fine18)",
    height: "44px",
    background: "var(--weft-color-accent)",
    "border-radius": "var(--weft-radius-pill)",
    "align-content": "center"
  }
};
import StandingFace from "./StandingFace.js";
import StatMark from "./StatMark.js";
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "CircleCard",
  props: {
    host: { type: String, required: true },
    photoUrl: { type: [String, null], required: false },
    joined: { type: Boolean, required: false, default: false },
    level: { type: String, required: true },
    member: { type: Boolean, required: false, default: false },
    memberWord: { type: String, required: true },
    share: { type: Number, required: false, default: 0 },
    far: { type: Boolean, required: false, default: false },
    watched: { type: String, required: true },
    watchedAbout: { type: String, required: true },
    answered: { type: String, required: true },
    answeredAbout: { type: String, required: true },
    given: { type: String, required: true },
    givenAbout: { type: String, required: true },
    toNext: { type: String, required: false, default: "" },
    joinLabel: { type: String, required: false, default: "" }
  },
  emits: ["join"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        _createElementVNode("div", _hoisted_2, [
          _createVNode(StandingFace, {
            name: props.host,
            photoUrl: props.photoUrl,
            share: props.share,
            far: props.far
          }, null, 8, ["name", "photoUrl", "share", "far"]),
          _createElementVNode("div", _hoisted_3, [
            _createElementVNode("span", _hoisted_4, _toDisplayString(props.host), 1),
            props.joined ? (_openBlock(), _createElementBlock("div", _hoisted_5, [
              _createElementVNode("span", {
                class: "weft-text",
                style: _normalizeStyle({
                  font: "var(--weft-type-micro)",
                  "font-weight": 700,
                  color: "var(--weft-color-onAccent)",
                  "font-variant-numeric": "tabular-nums",
                  padding: "var(--weft-space-xxs)",
                  background: props.member ? "var(--weft-color-accent)" : "var(--weft-color-fgMuted)",
                  "border-radius": "var(--weft-radius-pill)"
                })
              }, _toDisplayString(props.level), 5),
              props.member ? (_openBlock(), _createBlock(Icon, {
                key: 0,
                name: "check-circle",
                tint: "var(--weft-color-warning)",
                "aria-label": props.memberWord
              }, null, 8, ["aria-label"])) : _createCommentVNode("v-if", true)
            ])) : _createCommentVNode("v-if", true)
          ]),
          _cache[1] || (_cache[1] = _createElementVNode("div", { class: "weft-spacer" }, null, -1))
        ]),
        props.joined ? (_openBlock(), _createElementBlock(_Fragment, { key: 0 }, [
          _createElementVNode("div", _hoisted_6, [
            _createVNode(StatMark, {
              mark: "clock",
              value: props.watched,
              tint: "var(--weft-color-fg)",
              ink: "var(--weft-color-fg)",
              label: props.watchedAbout,
              style: { flex: "1 1 0%", "min-width": "0" }
            }, null, 8, ["value", "label"]),
            _createVNode(StatMark, {
              mark: "message",
              value: props.answered,
              tint: "var(--weft-color-fg)",
              ink: "var(--weft-color-fg)",
              label: props.answeredAbout,
              style: { flex: "1 1 0%", "min-width": "0" }
            }, null, 8, ["value", "label"]),
            _createVNode(StatMark, {
              mark: "gift",
              value: props.given,
              tint: "var(--weft-color-warning)",
              ink: "var(--weft-color-fg)",
              label: props.givenAbout,
              style: { flex: "1 1 0%", "min-width": "0" }
            }, null, 8, ["value", "label"])
          ]),
          !(props.toNext.length === 0) ? (_openBlock(), _createElementBlock("span", _hoisted_7, _toDisplayString(props.toNext), 1)) : _createCommentVNode("v-if", true)
        ], 64)) : !(props.joinLabel.length === 0) ? (_openBlock(), _createElementBlock("button", {
          key: 1,
          class: "weft-button",
          type: "button",
          onClick: _cache[0] || (_cache[0] = ($event) => emit("join")),
          "aria-label": props.joinLabel
        }, [
          _createElementVNode("span", _hoisted_9, _toDisplayString(props.joinLabel), 1)
        ], 8, _hoisted_8)) : _createCommentVNode("v-if", true)
      ]);
    };
  }
});
