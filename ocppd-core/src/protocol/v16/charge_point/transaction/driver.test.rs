use crate::api::event::LinkEvent;
use crate::api::intent::{EvSpec, Intent};
use crate::api::io::Input;
use crate::fixtures::v16::fake_csms::{Csms, MINUTE, authorize};
use crate::protocol::v16::event::EventKind;
use crate::protocol::v16::messages::availability::ChargePointStatus;
use crate::protocol::v16::messages::datatypes::id_tag::AuthorizationStatus;
use crate::protocol::v16::messages::transaction::Reason;
use crate::station::connector::Cable;
use serde_json::{Value, json};

fn plug_in() -> Intent {
    Intent::PlugIn {
        connector: 1,
        ev: EvSpec::default(),
    }
}

fn swiped() -> Csms {
    let mut csms = Csms::booted();
    csms.intent(0, plug_in());
    csms.intent(0, authorize("TAG1"));
    csms
}

fn rejected(csms: &mut Csms, intent: Intent) -> Vec<EventKind> {
    csms.events.clear();
    csms.intent(0, intent);
    csms.events.clone()
}

fn intent_rejected(connector: Option<u32>, reason: &str) -> Vec<EventKind> {
    vec![EventKind::Link(LinkEvent::IntentRejected {
        connector,
        reason: reason.into(),
    })]
}

fn plugged() -> Csms {
    let mut csms = Csms::booted();
    csms.intent(0, plug_in());
    csms
}

fn offline() -> Csms {
    let mut offline = Csms::booted();
    offline.input(0, Input::Disconnected);
    offline.events.clear();
    offline
}

#[test]
fn given_swiped_tag_when_authorize_blocked_then_nothing_starts_and_still_preparing() {
    let mut csms = swiped();

    csms.answer(0, json!({"idTagInfo": {"status": "Blocked"}}));

    assert!(csms.events.contains(&EventKind::Authorization {
        connector: Some(1),
        id_tag: "TAG1".into(),
        status: AuthorizationStatus::Blocked
    }));
    assert!(csms.sent("StartTransaction").is_empty());
    assert_eq!(csms.statuses(), vec![ChargePointStatus::Preparing]);
}

#[test]
fn given_start_transaction_sent_when_answered_invalid_then_stopped_as_deauthorized() {
    let mut csms = swiped();
    csms.answer(0, json!({"idTagInfo": {"status": "Accepted"}}));

    csms.answer(
        0,
        json!({"idTagInfo": {"status": "Invalid"}, "transactionId": 7}),
    );

    let stop = &csms.sent("StopTransaction")[0];
    assert_eq!(stop["reason"], "DeAuthorized");
    assert_eq!(stop["meterStop"], 0);
    assert_eq!(csms.statuses().last(), Some(&ChargePointStatus::Finishing));
}

#[test]
fn given_charging_ev_when_unplugged_then_stopped_as_ev_disconnected_and_available() {
    let mut csms = Csms::charging(0, EvSpec::default());

    csms.intent(5 * MINUTE, Intent::Unplug { connector: 1 });

    let stop = &csms.sent("StopTransaction")[0];
    assert_eq!(stop["reason"], "EVDisconnected");
    assert!(csms.events.contains(&EventKind::TransactionStopped {
        connector: 1,
        transaction_id: Some(42),
        reason: Reason::EvDisconnected
    }));
    assert_eq!(csms.statuses().last(), Some(&ChargePointStatus::Available));
}

#[test]
fn given_one_connector_when_connectors_0_and_2_stopped_then_rejected_as_unknown() {
    for connector in [2, 0] {
        let mut csms = Csms::booted();

        let events = rejected(&mut csms, Intent::Stop { connector });

        assert_eq!(
            events,
            intent_rejected(Some(connector), "unknown connector")
        );
    }
}

#[test]
fn given_nothing_plugged_when_unplugged_then_rejected() {
    let mut csms = Csms::booted();

    let events = rejected(&mut csms, Intent::Unplug { connector: 1 });

    assert_eq!(events, intent_rejected(Some(1), "nothing plugged in"));
}

#[test]
fn given_no_transaction_when_stopped_then_rejected() {
    let mut csms = Csms::booted();

    let events = rejected(&mut csms, Intent::Stop { connector: 1 });

    assert_eq!(events, intent_rejected(Some(1), "no active transaction"));
}

#[test]
fn given_plugged_ev_when_plugged_again_then_rejected_and_only_one_status_sent() {
    let mut csms = plugged();

    let events = rejected(&mut csms, plug_in());

    assert_eq!(events, intent_rejected(Some(1), "already plugged in"));
    let actions: Vec<&str> = csms
        .sent
        .iter()
        .map(|(action, _)| action.as_str())
        .collect();
    assert_eq!(actions, vec!["StatusNotification"]);
}

#[test]
fn given_booted_charge_point_when_tag_over_20_characters_swiped_then_rejected() {
    let mut csms = Csms::booted();
    let intent = authorize("an id tag over twenty");
    let connector = intent.connector();

    let events = rejected(&mut csms, intent);

    assert_eq!(
        events,
        intent_rejected(
            connector,
            "\"an id tag over twenty\" is longer than 20 characters"
        )
    );
}

#[test]
fn given_offline_charge_point_when_ev_plugged_then_nothing_rejected() {
    let mut offline = offline();

    offline.intent(0, plug_in());

    assert!(offline.events.is_empty());
}

#[test]
fn given_offline_with_plugged_ev_when_unlisted_tag_swiped_then_rejected_as_offline() {
    let mut offline = offline();
    offline.intent(0, plug_in());

    offline.intent(0, authorize("TAG1"));

    assert_eq!(offline.events, intent_rejected(Some(1), "offline"));
}

fn power_returns(csms: &mut Csms, now: u64) {
    csms.input(now, Input::Disconnected);
    csms.input(now + MINUTE, Input::Connected);
    csms.answer(
        now + MINUTE,
        json!({"status": "Accepted", "currentTime": "1970-01-01T00:02:00Z", "interval": 300}),
    );
}

#[test]
fn given_charging_ev_when_power_cut_then_stopped_as_power_loss_and_down_once_drained_per_tc_032_1()
{
    let mut csms = Csms::charging(0, EvSpec::default());

    csms.intent(MINUTE, Intent::PowerCut);

    assert!(csms.closed, "down once the outbox is drained");
    assert_eq!(csms.sent("StopTransaction")[0]["reason"], "PowerLoss");
}

#[test]
fn given_power_cut_while_charging_when_power_returns_then_finishing_reported_before_and_booted_again_with_the_ev_plugged_per_tc_032_1()
 {
    let mut csms = Csms::charging(0, EvSpec::default());
    csms.intent(MINUTE, Intent::PowerCut);

    power_returns(&mut csms, MINUTE);

    let order: Vec<(String, String)> = csms
        .sent
        .iter()
        .map(|(action, payload)| {
            (
                action.clone(),
                payload["status"].as_str().unwrap_or("").to_owned(),
            )
        })
        .collect();
    let finishing = order
        .iter()
        .position(|(action, status)| action == "StatusNotification" && status == "Finishing");
    let boot = order
        .iter()
        .position(|(action, _)| action == "BootNotification");
    assert!(
        finishing < boot && finishing.is_some(),
        "Finishing before going down: {order:?}"
    );
    assert_eq!(csms.sent("BootNotification").len(), 1, "booted again");
    let after_boot = *csms.statuses().last().unwrap();
    assert!(
        matches!(
            after_boot,
            ChargePointStatus::Finishing | ChargePointStatus::Preparing
        ),
        "EV still plugged: {after_boot:?}"
    );
}

fn actions(csms: &Csms) -> Vec<String> {
    csms.sent.iter().map(|(action, _)| action.clone()).collect()
}

#[test]
fn given_no_backup_power_when_power_cut_then_down_at_once_without_stopping_the_transaction_per_tc_032_2()
 {
    let mut csms = Csms::charging(0, EvSpec::default());
    csms.intent(MINUTE, Intent::BackupPower { backup: false });

    csms.intent(MINUTE, Intent::PowerCut);

    assert!(csms.closed, "down without waiting to be answered");
    assert!(csms.sent("StopTransaction").is_empty());
}

#[test]
fn given_no_backup_power_when_power_returns_then_the_transaction_stops_as_power_loss_after_the_boot_per_tc_032_2()
 {
    let mut csms = Csms::charging(0, EvSpec::default());
    csms.intent(MINUTE, Intent::BackupPower { backup: false });
    csms.intent(MINUTE, Intent::PowerCut);

    power_returns(&mut csms, MINUTE);

    let order = actions(&csms);
    let boot = order.iter().position(|action| action == "BootNotification");
    let stop = order.iter().position(|action| action == "StopTransaction");
    assert!(
        boot < stop && stop.is_some(),
        "stopped after the boot: {order:?}"
    );
    assert_eq!(csms.sent("StopTransaction")[0]["reason"], "PowerLoss");
}

#[test]
fn given_backup_power_back_when_power_cut_then_stopped_before_going_down_per_tc_032_1() {
    let mut csms = Csms::charging(0, EvSpec::default());
    csms.intent(MINUTE, Intent::BackupPower { backup: false });
    csms.intent(MINUTE, Intent::BackupPower { backup: true });

    csms.intent(MINUTE, Intent::PowerCut);

    assert_eq!(csms.sent("StopTransaction")[0]["reason"], "PowerLoss");
}

#[test]
fn given_inoperative_station_cut_from_power_when_power_returns_then_still_unavailable_per_tc_034() {
    let mut csms = Csms::booted();
    let inoperative = json!({"connectorId": 0, "type": "Inoperative"});
    csms.call(0, "ChangeAvailability", inoperative);
    csms.intent(MINUTE, Intent::PowerCut);

    power_returns(&mut csms, MINUTE);

    let last = csms.sent("StatusNotification").pop().unwrap();
    assert_eq!(last["status"], "Unavailable");
}

#[test]
fn given_charging_ev_when_shut_down_then_the_transaction_stops_as_other_and_the_station_finishes_once_it_is_answered()
 {
    let mut csms = Csms::charging(0, EvSpec::default());
    csms.answered_by_test.push("StopTransaction");

    csms.intent(MINUTE, Intent::Shutdown);
    let waiting = csms.charge_point.finished(MINUTE);
    csms.answer(MINUTE, json!({"idTagInfo": {"status": "Accepted"}}));

    assert_eq!(csms.sent("StopTransaction")[0]["reason"], "Other");
    assert!(!waiting, "not finished while the stop is unanswered");
    assert!(csms.charge_point.finished(MINUTE));
}

#[test]
fn given_idle_station_when_shut_down_then_it_is_finished_without_sending_anything() {
    let mut csms = Csms::booted();
    let before = csms.sent.len();

    csms.intent(MINUTE, Intent::Shutdown);

    assert!(csms.charge_point.finished(MINUTE));
    assert_eq!(csms.sent.len(), before);
}

#[test]
fn given_ev_with_four_onboard_phases_when_plugged_in_then_rejected_and_nothing_plugged() {
    let mut csms = Csms::booted();
    let ev = EvSpec {
        ac_phases: 4,
        ..EvSpec::default()
    };

    let events = rejected(&mut csms, Intent::PlugIn { connector: 1, ev });

    assert_eq!(events, intent_rejected(Some(1), "ac_phases must be 1 to 3"));
    assert!(csms.sent.is_empty());
}

#[test]
fn given_charging_ev_when_the_same_tag_swiped_then_stopped_locally() {
    let mut csms = Csms::charging(0, EvSpec::default());

    csms.intent(MINUTE, authorize("TAG1"));

    assert_eq!(csms.sent("StopTransaction")[0]["reason"], "Local");
}

#[test]
fn given_charging_ev_when_another_tag_swiped_then_rejected_as_transaction_in_progress() {
    let mut csms = Csms::charging(0, EvSpec::default());

    let events = rejected(&mut csms, authorize("TAG2"));

    assert_eq!(events, intent_rejected(Some(1), "transaction in progress"));
    assert!(csms.sent("StopTransaction").is_empty());
}

fn charging_with_a_parent_tag() -> Csms {
    let mut csms = swiped();
    csms.answer(0, json!({"idTagInfo": {"status": "Accepted"}}));
    let info = json!({"status": "Accepted", "parentIdTag": "FLEET"});
    csms.answer(0, json!({"idTagInfo": info, "transactionId": 42}));
    csms
}

fn parent_reply(parent: &str) -> Value {
    json!({"idTagInfo": {"status": "Accepted", "parentIdTag": parent}})
}

#[test]
fn given_a_parent_tag_when_another_tag_of_that_parent_swiped_then_authorized_and_stopped_by_it() {
    let mut csms = charging_with_a_parent_tag();

    csms.intent(MINUTE, authorize("TAG2"));
    csms.answer(MINUTE, parent_reply("FLEET"));

    let stopped = &csms.sent("StopTransaction")[0];
    assert_eq!(
        (&stopped["idTag"], &stopped["reason"]),
        (&json!("TAG2"), &json!("Local"))
    );
}

#[test]
fn given_a_parent_tag_when_a_tag_of_another_parent_swiped_then_still_charging() {
    let mut csms = charging_with_a_parent_tag();

    csms.intent(MINUTE, authorize("TAG2"));
    csms.answer(MINUTE, parent_reply("OTHER"));

    assert!(csms.sent("StopTransaction").is_empty());
}

#[test]
fn given_a_failed_authorize_to_stop_when_swiped_again_then_authorize_sent_again() {
    let mut csms = charging_with_a_parent_tag();
    csms.intent(MINUTE, authorize("TAG2"));
    csms.fail(MINUTE);

    csms.intent(MINUTE, authorize("TAG2"));

    assert_eq!(csms.sent("Authorize").len(), 3);
}

const UNPLUG_EV: Intent = Intent::UnplugEv { connector: 1 };
const UNPLUG: Intent = Intent::Unplug { connector: 1 };

fn keeping_the_transaction(cable: Cable) -> Csms {
    let mut csms = Csms::charging(0, EvSpec::default());
    csms.charge_point.station.connectors[0].cable = cable;
    csms.configure(0, "StopTransactionOnEVSideDisconnect", "false");
    csms
}

fn last_notification(csms: &Csms) -> (Value, Value) {
    let sent = csms.sent("StatusNotification");
    let last = sent.last().expect("no status notification");
    (last["status"].clone(), last["info"].clone())
}

fn remote_stop(csms: &mut Csms, now: u64) {
    csms.call(now, "RemoteStopTransaction", json!({"transactionId": 42}));
}

#[test]
fn given_the_setting_false_when_the_car_unplugs_then_suspended_and_still_in_transaction() {
    for cable in [Cable::Fixed, Cable::Socket] {
        let mut csms = keeping_the_transaction(cable);

        csms.intent(MINUTE, UNPLUG_EV);

        assert!(csms.sent("StopTransaction").is_empty());
        assert_eq!(
            last_notification(&csms),
            (json!("SuspendedEV"), json!("EV side disconnected"))
        );
    }
}

#[test]
fn given_the_setting_false_when_a_suspended_car_unplugs_then_the_disconnect_is_notified() {
    let mut csms = keeping_the_transaction(Cable::Fixed);
    csms.intent(MINUTE, Intent::SuspendEv { connector: 1 });

    csms.intent(2 * MINUTE, UNPLUG_EV);

    assert_eq!(
        last_notification(&csms),
        (json!("SuspendedEV"), json!("EV side disconnected"))
    );
}

#[test]
fn given_the_setting_false_when_the_car_returns_then_charging_again() {
    let mut csms = keeping_the_transaction(Cable::Fixed);
    csms.intent(MINUTE, UNPLUG_EV);

    csms.intent(2 * MINUTE, plug_in());
    csms.tick(3 * MINUTE);

    assert_eq!(csms.statuses().last(), Some(&ChargePointStatus::Charging));
}

#[test]
fn given_the_car_gone_when_remote_stopped_then_free_or_finishing_by_cable() {
    for (cable, status) in [
        (Cable::Fixed, ChargePointStatus::Available),
        (Cable::Socket, ChargePointStatus::Finishing),
    ] {
        let mut csms = keeping_the_transaction(cable);
        csms.intent(MINUTE, UNPLUG_EV);

        remote_stop(&mut csms, 2 * MINUTE);

        assert_eq!(csms.sent("StopTransaction")[0]["reason"], "Remote");
        assert_eq!(csms.statuses().last(), Some(&status));
    }
}

#[test]
fn given_the_setting_false_and_a_fixed_cable_when_unplugged_then_still_in_transaction() {
    let mut csms = keeping_the_transaction(Cable::Fixed);

    csms.intent(MINUTE, UNPLUG);

    assert!(csms.sent("StopTransaction").is_empty());
}

#[test]
fn given_the_setting_false_and_a_socket_when_unplugged_in_transaction_then_cable_locked() {
    let mut csms = keeping_the_transaction(Cable::Socket);
    csms.intent(MINUTE, UNPLUG_EV);

    let events = rejected(&mut csms, UNPLUG);

    assert_eq!(events, intent_rejected(Some(1), "cable locked"));
}

#[test]
fn given_the_setting_false_when_the_car_leaves_before_the_start_reply_then_kept() {
    let mut csms = Csms::booted();
    csms.configure(0, "StopTransactionOnEVSideDisconnect", "false");
    csms.intent(0, plug_in());
    csms.intent(0, authorize("TAG1"));
    csms.answer(0, json!({"idTagInfo": {"status": "Accepted"}}));
    csms.intent(0, UNPLUG_EV);

    csms.answer(
        0,
        json!({"idTagInfo": {"status": "Accepted"}, "transactionId": 42}),
    );

    assert!(csms.sent("StopTransaction").is_empty());
}
