<h1 align="center">Quest Foglight Db - Database Performance Monitoring on Windows 10/11</h1>

<p align="center"><i>A Windows monitoring console from Quest Software that watches database instances, analyzes SQL workloads, and correlates wait events with capacity trends. It is built for database administrators and IT operations teams who need to catch slowdowns before users report them.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2b8a3e?style=flat&labelColor=555" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2b8a3e?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-2563eb?style=flat&labelColor=555" alt="Release v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Quest Foglight Db on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://deepskyshell.github.io/quest-foglight-db/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Quest Foglight Db

Quest Foglight Db is a database performance monitoring tool from Quest Software for Windows 10 and 11. It collects instance health, SQL workload, and wait event data across the databases in an environment, then presents them in dashboards and historical trends. Where many monitoring products stop at basic uptime and CPU graphs, Foglight Db goes deeper into what individual statements and wait classes are doing to response time.

The program was made for the daily work of database administrators: finding the query behind a sudden slowdown, separating a storage bottleneck from a locking issue, and showing how storage and workload growth will look months from now. On Windows it installs as a monitoring server and console, connects to database instances over the network, and stores collected metrics for trending and review. It works alongside native database utilities and scripting tools rather than replacing them, giving you a single place to see every instance side by side.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | 4-core x64 processor | 8-core x64 processor |
| RAM | 8 GB | 16 GB or more |
| Network | 10 Mbps link to monitored instances | 1 Gbps link, low-latency to database hosts |
| Storage | 20 GB free for the monitoring repository | 100 GB or more on fast SSD storage |
| Monitored databases | One supported instance with a monitoring account | Multiple instances across several database engines |

## What It Does

* Collects health metrics from SQL Server, Oracle, and other supported database instances on a schedule.
* Analyzes SQL workload to surface the statements consuming the most time and resources.
* Breaks down wait events so you can see whether time is spent on I/O, locks, or CPU.
* Renders instance health dashboards that show status, activity, and alarms at a glance.
* Projects capacity trends by charting storage, connections, and workload growth over time.
* Raises alarms when thresholds for waits, blocking, or resource use are crossed.
* Correlates a slowdown on one instance with waits and statements recorded on the others.

## Why It's Useful

When a database slows down, the symptoms rarely point straight at the cause. A long-running report might really be waiting on a lock held by a short transaction, or the host might be starved for disk throughput. Foglight Db records waits and statements as they happen, so when someone says the system was slow at 9:15 AM you can go back to that window and see what the instance was actually doing, rather than guessing from the current state.

Capacity planning is the other place it earns its keep. Storage fills up quietly, and connection counts creep upward with every new application release. Trend charts turn those slow changes into something you can show in a planning meeting, so you can order disks or adjust limits before an outage forces the issue.

For teams running more than a handful of instances, the health dashboard replaces a routine of logging into each server one by one. You get a single view of every instance, and alarms route attention to the one that needs it instead of requiring a daily sweep.

## Getting Started

1. Run the Windows installer and complete the setup wizard, accepting the default installation path or choosing one on a fast drive.
2. Open the Foglight console and sign in with the administrator account you created during setup.
3. Go to Administration > Agents > Database and add your first instance, supplying the host name, port, and a monitoring account with read access.
4. Wait a few minutes for the first collection cycle, then open Dashboards > Database Health to confirm the instance appears with live metrics.
5. Open Alarms > Configuration and enable the default threshold set so you get notified about blocking and wait spikes.

## Common Tasks

**Find the query behind a slow period.** Open the SQL Workload dashboard, set the time range to the window when users reported slowness, and sort by total time. The top statement usually points at the cause.

**Compare wait events across instances.** Go to the Wait Events view and add the instances you want side by side. The breakdown shows whether the problem is concentrated on one host or shared across all of them.

**Project storage growth.** Open Capacity Trending, pick the instance and the storage metric, and extend the range to twelve months. The trend line estimates when the current volume will run out.

**Set an alarm for blocking.** In Alarms > Configuration, create a rule on the blocking wait class for the instance and set the threshold to your team's tolerance. Notifications can go to email or the console.

## FAQ

### Does Quest Foglight Db monitor cloud-hosted databases as well as on-premises ones?
Yes. The database agents connect over the network, so instances running in cloud infrastructure are monitored the same way as local ones, provided the network path and monitoring account are set up.

### How much history does the monitoring repository keep by default?
The default retention keeps detailed data for a short window and rolls older metrics into hourly and daily aggregates. Retention periods are adjustable in the repository settings if you need longer history for trending.

### Can several administrators use the console at the same time?
Yes. The console supports multiple user accounts with role-based permissions, so junior staff can view dashboards while senior administrators manage agents and alarm rules.

### What happens to monitoring if the Foglight server goes offline?
Collection pauses while the server is down, and agents reconnect automatically when it returns. Metrics from the outage window are not backfilled, so check the alarm history after any server restart.

## Notes

Quest Foglight is a product of Quest Software. Database engine names such as SQL Server and Oracle are trademarks of their respective owners. Feature availability and monitored platform support can differ between releases, so check the documentation for your installed version.