import { defineComponent as _defineComponent } from "vue";
import { unref as _unref, createVNode as _createVNode, openBlock as _openBlock, createBlock as _createBlock, createCommentVNode as _createCommentVNode, Fragment as _Fragment, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = {
  class: "weft-more-tiles weft-grid",
  style: { "--weft-columns": 4, gap: "var(--weft-space-snug)", width: "100%" }
};
import { t } from "./i18n.ts";
import ActionTile from "./ActionTile.js";
export default _defineComponent({
  __name: "MoreTiles",
  props: {
    hosting: { type: Boolean, required: false, default: false },
    carrying: { type: Boolean, required: false, default: true },
    publishing: { type: Boolean, required: false, default: false },
    cameraOff: { type: Boolean, required: false, default: false },
    chatHidden: { type: Boolean, required: false, default: false },
    waiting: { type: Number, required: false, default: 0 },
    shared: { type: Boolean, required: false, default: false },
    othersHushed: { type: Boolean, required: false, default: false },
    canBring: { type: Boolean, required: false, default: false },
    soundWord: { type: String, required: false, default: "" },
    soundOn: { type: Boolean, required: false, default: true },
    storyWord: { type: String, required: false, default: "" },
    storyLabel: { type: String, required: false, default: "" },
    storyOn: { type: Boolean, required: false, default: false }
  },
  emits: ["ask"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        _createVNode(ActionTile, {
          mark: "collapse",
          word: _unref(t)("live.minimize"),
          label: _unref(t)("live.room.keep.watching.in.a.corner"),
          onTap: _cache[0] || (_cache[0] = ($event) => emit("ask", "small"))
        }, null, 8, ["word", "label"]),
        _createVNode(ActionTile, {
          mark: "message",
          word: _unref(t)("chat.chat"),
          label: props.chatHidden ? _unref(t)("live.show.chat") : _unref(t)("live.hide.chat"),
          on: !props.chatHidden,
          onTap: _cache[1] || (_cache[1] = ($event) => emit("ask", "chat"))
        }, null, 8, ["word", "label", "on"]),
        !(props.soundWord.length === 0) ? (_openBlock(), _createBlock(ActionTile, {
          key: 0,
          mark: props.soundOn ? "volume" : "volume-x",
          word: props.soundWord,
          label: props.soundOn ? _unref(t)("live.room.sound.on") : _unref(t)("live.room.sound.off"),
          on: props.soundOn,
          onTap: _cache[2] || (_cache[2] = ($event) => emit("ask", "sound"))
        }, null, 8, ["mark", "word", "label", "on"])) : _createCommentVNode("v-if", true),
        !(props.storyWord.length === 0) ? (_openBlock(), _createBlock(ActionTile, {
          key: 1,
          mark: "image",
          word: props.storyWord,
          label: props.storyLabel,
          on: props.storyOn,
          onTap: _cache[3] || (_cache[3] = ($event) => emit("ask", "story"))
        }, null, 8, ["word", "label", "on"])) : _createCommentVNode("v-if", true),
        props.carrying && props.hosting ? (_openBlock(), _createBlock(ActionTile, {
          key: 2,
          mark: "bolt",
          word: _unref(t)("live.match.match"),
          label: _unref(t)("live.match.start.a.match"),
          onTap: _cache[4] || (_cache[4] = ($event) => emit("ask", "match"))
        }, null, 8, ["word", "label"])) : _createCommentVNode("v-if", true),
        props.carrying && props.canBring ? (_openBlock(), _createBlock(ActionTile, {
          key: 3,
          mark: "users",
          word: _unref(t)("live.match.bring.in"),
          label: _unref(t)("live.match.bring.in.another.host"),
          onTap: _cache[5] || (_cache[5] = ($event) => emit("ask", "bring"))
        }, null, 8, ["word", "label"])) : _createCommentVNode("v-if", true),
        props.carrying && props.shared ? (_openBlock(), _createBlock(ActionTile, {
          key: 4,
          mark: "volume-x",
          word: _unref(t)("live.match.other.stages"),
          label: props.othersHushed ? _unref(t)("live.match.unmute.other.stages") : _unref(t)("live.match.mute.other.stages"),
          on: props.othersHushed,
          onTap: _cache[6] || (_cache[6] = ($event) => emit("ask", "mute-stages"))
        }, null, 8, ["word", "label", "on"])) : _createCommentVNode("v-if", true),
        props.carrying && props.shared && props.hosting ? (_openBlock(), _createBlock(ActionTile, {
          key: 5,
          mark: "door",
          word: _unref(t)("live.match.stage"),
          label: _unref(t)("live.match.leave.the.stage"),
          onTap: _cache[7] || (_cache[7] = ($event) => emit("ask", "leave-stage"))
        }, null, 8, ["word", "label"])) : _createCommentVNode("v-if", true),
        props.carrying && props.hosting ? (_openBlock(), _createElementBlock(_Fragment, { key: 6 }, [
          _createVNode(ActionTile, {
            mark: "mic-off",
            word: _unref(t)("live.room.mute.everyone"),
            label: _unref(t)("live.room.silence.every.stage.mic"),
            onTap: _cache[8] || (_cache[8] = ($event) => emit("ask", "mute-all"))
          }, null, 8, ["word", "label"]),
          _createVNode(ActionTile, {
            mark: "grid",
            word: _unref(t)("live.room.the.stage"),
            label: _unref(t)("live.room.arrange.the.stage"),
            onTap: _cache[9] || (_cache[9] = ($event) => emit("ask", "layout"))
          }, null, 8, ["word", "label"])
        ], 64)) : _createCommentVNode("v-if", true),
        props.carrying && props.publishing && !props.cameraOff ? (_openBlock(), _createBlock(ActionTile, {
          key: 7,
          mark: "sparkles",
          word: _unref(t)("calls.looks"),
          label: _unref(t)("live.room.looks"),
          onTap: _cache[10] || (_cache[10] = ($event) => emit("ask", "looks"))
        }, null, 8, ["word", "label"])) : _createCommentVNode("v-if", true),
        props.carrying && props.hosting ? (_openBlock(), _createElementBlock(_Fragment, { key: 8 }, [
          _createVNode(ActionTile, {
            mark: "users",
            word: _unref(t)("live.room.guests"),
            label: props.waiting > 0 ? _unref(t)("live.room.n.waiting.for.the.stage", { n: String(props.waiting) }) : _unref(t)("live.room.guests"),
            onTap: _cache[11] || (_cache[11] = ($event) => emit("ask", "guests"))
          }, null, 8, ["word", "label"]),
          _createVNode(ActionTile, {
            mark: "sliders",
            word: _unref(t)("live.room.room"),
            label: _unref(t)("live.room.your.room"),
            onTap: _cache[12] || (_cache[12] = ($event) => emit("ask", "panel"))
          }, null, 8, ["word", "label"])
        ], 64)) : _createCommentVNode("v-if", true),
        props.carrying && props.publishing && !props.hosting ? (_openBlock(), _createBlock(ActionTile, {
          key: 9,
          mark: "chevron-down",
          word: _unref(t)("live.room.step.down"),
          label: _unref(t)("live.room.step.down.from.the.stage"),
          onTap: _cache[13] || (_cache[13] = ($event) => emit("ask", "down"))
        }, null, 8, ["word", "label"])) : _createCommentVNode("v-if", true),
        !props.hosting ? (_openBlock(), _createBlock(ActionTile, {
          key: 10,
          mark: "flag",
          word: _unref(t)("live.report"),
          label: _unref(t)("live.room.report.this.live"),
          onTap: _cache[14] || (_cache[14] = ($event) => emit("ask", "report"))
        }, null, 8, ["word", "label"])) : _createCommentVNode("v-if", true)
      ]);
    };
  }
});
