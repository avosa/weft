import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, toDisplayString as _toDisplayString, createElementVNode as _createElementVNode, openBlock as _openBlock, createElementBlock as _createElementBlock, createCommentVNode as _createCommentVNode, createBlock as _createBlock } from "vue";
const _hoisted_1 = {
  class: "weft-live-ended-card weft-vstack",
  style: { gap: "var(--weft-space-lg)", padding: "var(--weft-space-xl)", width: "100%", "max-width": "340px" }
};
const _hoisted_2 = {
  class: "weft-text",
  style: { font: "var(--weft-type-title)", color: "var(--weft-color-onMedia)" },
  role: "heading",
  "aria-level": "2"
};
const _hoisted_3 = {
  key: 0,
  class: "weft-text",
  style: { font: "var(--weft-type-callout)", "font-weight": 700, color: "var(--weft-color-onMediaMuted)" }
};
const _hoisted_4 = {
  key: 1,
  class: "weft-text",
  style: {
    font: "var(--weft-type-callout)",
    "font-weight": 700,
    color: "var(--weft-color-onMediaMuted)",
    "font-variant-numeric": "tabular-nums"
  }
};
const _hoisted_5 = {
  key: 2,
  class: "weft-hstack",
  style: { gap: "var(--weft-space-lg)" }
};
const _hoisted_6 = ["aria-label"];
const _hoisted_7 = {
  class: "weft-hstack",
  style: {
    gap: "var(--weft-space-xs)",
    "padding-inline": "var(--weft-space-md)",
    height: "42px",
    background: "var(--weft-color-onMediaFaint)",
    "border-radius": "var(--weft-radius-pill)"
  }
};
const _hoisted_8 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-callout)",
    "font-weight": 700,
    color: "var(--weft-color-onMedia)",
    "--weft-line-limit": 1
  }
};
const _hoisted_9 = {
  class: "weft-hstack",
  style: { gap: "var(--weft-space-xs)" }
};
const _hoisted_10 = ["aria-label"];
const _hoisted_11 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-callout)",
    "font-weight": 800,
    color: "var(--weft-color-onAccent)",
    "padding-inline": "var(--weft-space-fine18)",
    height: "46px",
    background: "var(--weft-color-accent)",
    "border-radius": "var(--weft-radius-pill)",
    "align-content": "center"
  }
};
const _hoisted_12 = ["aria-label"];
const _hoisted_13 = {
  class: "weft-zstack",
  style: {
    width: "46px",
    height: "46px",
    background: "var(--weft-color-onMediaFaint)",
    "border-radius": "var(--weft-radius-pill)"
  }
};
const _hoisted_14 = ["aria-label"];
const _hoisted_15 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-callout)",
    "font-weight": 800,
    color: "var(--weft-color-onMedia)",
    "padding-inline": "var(--weft-space-fine22)",
    height: "46px",
    background: "var(--weft-color-onMediaFaint)",
    "border-radius": "var(--weft-radius-pill)",
    "align-content": "center"
  }
};
import StatMark from "./StatMark.js";
const LiveRingAvatar = { name: "LiveRingAvatar", render: () => null };
const WeftPersonFace = { name: "WeftPersonFace", render: () => null };
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "LiveEndedCard",
  props: {
    hostName: { type: String, required: true },
    photoUrl: { type: [String, null], required: false },
    clock: { type: String, required: false, default: "" },
    endedLabel: { type: String, required: false, default: "" },
    tooLate: { type: Boolean, required: false, default: false },
    hosting: { type: Boolean, required: false, default: false },
    viewers: { type: String, required: false, default: "" },
    viewersLabel: { type: String, required: false, default: "" },
    hearts: { type: String, required: false, default: "" },
    heartsLabel: { type: String, required: false, default: "" },
    gifts: { type: String, required: false, default: "" },
    giftsLabel: { type: String, required: false, default: "" },
    earned: { type: String, required: false, default: "" },
    earnedLabel: { type: String, required: false, default: "" },
    sentTo: { type: String, required: false, default: "" },
    sentToLabel: { type: String, required: false, default: "" },
    following: { type: Boolean, required: false, default: false },
    actLabel: { type: String, required: false, default: "" },
    doneLabel: { type: String, required: true },
    messageLabel: { type: String, required: false, default: "" }
  },
  emits: ["act", "message", "goOn", "done"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        _createVNode(LiveRingAvatar, {
          url: props.photoUrl,
          name: props.hostName
        }, null, 8, ["url", "name"]),
        _createElementVNode("span", _hoisted_2, _toDisplayString(props.hostName), 1),
        props.tooLate ? (_openBlock(), _createElementBlock("span", _hoisted_3, _toDisplayString(props.endedLabel), 1)) : (_openBlock(), _createElementBlock("span", _hoisted_4, _toDisplayString(props.clock), 1)),
        props.hosting && !props.tooLate ? (_openBlock(), _createElementBlock("div", _hoisted_5, [
          _createVNode(StatMark, {
            mark: "eye",
            value: props.viewers,
            label: props.viewersLabel
          }, null, 8, ["value", "label"]),
          _createVNode(StatMark, {
            mark: "heart-fill",
            value: props.hearts,
            tint: "var(--weft-color-coral)",
            label: props.heartsLabel
          }, null, 8, ["value", "label"]),
          _createVNode(StatMark, {
            mark: "gift",
            value: props.gifts,
            tint: "var(--weft-color-warning)",
            label: props.giftsLabel
          }, null, 8, ["value", "label"]),
          !(props.earned.length === 0) ? (_openBlock(), _createBlock(StatMark, {
            key: 0,
            mark: "card",
            value: props.earned,
            tint: "var(--weft-color-lime)",
            label: props.earnedLabel
          }, null, 8, ["value", "label"])) : _createCommentVNode("v-if", true)
        ])) : _createCommentVNode("v-if", true),
        !(props.sentTo.length === 0) ? (_openBlock(), _createElementBlock("button", {
          key: 3,
          class: "weft-button",
          type: "button",
          onClick: _cache[0] || (_cache[0] = ($event) => emit("goOn")),
          "aria-label": props.sentToLabel
        }, [
          _createElementVNode("div", _hoisted_7, [
            _createVNode(WeftPersonFace, {
              name: props.sentTo,
              size: 24
            }, null, 8, ["name"]),
            _createElementVNode("span", _hoisted_8, _toDisplayString(props.sentTo), 1),
            _createVNode(Icon, {
              name: "chevron-right",
              tint: "var(--weft-color-onMediaMuted)"
            })
          ])
        ], 8, _hoisted_6)) : _createCommentVNode("v-if", true),
        _createElementVNode("div", _hoisted_9, [
          props.hosting || !props.following ? (_openBlock(), _createElementBlock("button", {
            key: 0,
            class: "weft-button",
            type: "button",
            onClick: _cache[1] || (_cache[1] = ($event) => emit("act")),
            "aria-label": props.actLabel
          }, [
            _createElementVNode("span", _hoisted_11, _toDisplayString(props.actLabel), 1)
          ], 8, _hoisted_10)) : (_openBlock(), _createElementBlock("button", {
            key: 1,
            class: "weft-button",
            type: "button",
            onClick: _cache[2] || (_cache[2] = ($event) => emit("message")),
            "aria-label": props.messageLabel
          }, [
            _createElementVNode("div", _hoisted_13, [
              _createVNode(Icon, {
                name: "message",
                tint: "var(--weft-color-onMedia)"
              })
            ])
          ], 8, _hoisted_12)),
          _createElementVNode("button", {
            class: "weft-button",
            type: "button",
            onClick: _cache[3] || (_cache[3] = ($event) => emit("done")),
            "aria-label": props.doneLabel
          }, [
            _createElementVNode("span", _hoisted_15, _toDisplayString(props.doneLabel), 1)
          ], 8, _hoisted_14)
        ])
      ]);
    };
  }
});
