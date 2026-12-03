class PersonalProfile {
  final String id;
  final String employeeCode;
  final String email;
  final String role;
  final String fullName;
  final String? phone;
  final String? avatarUrl;
  final String jobTitle;
  final String departmentName;
  final String officeName;
  final String officeAddress;
  final String shiftName;
  final String shiftStartTime;
  final String shiftEndTime;
  final String? managerName;
  final String employmentStatus;
  final String joinDate;
  final String? dateOfBirth;
  final String? gender;
  final String? address;
  final String? emergencyContactName;
  final String? emergencyContactPhone;
  final String? boundDeviceName;

  const PersonalProfile({
    required this.id,
    required this.employeeCode,
    required this.email,
    required this.role,
    required this.fullName,
    this.phone,
    this.avatarUrl,
    required this.jobTitle,
    required this.departmentName,
    required this.officeName,
    required this.officeAddress,
    required this.shiftName,
    required this.shiftStartTime,
    required this.shiftEndTime,
    this.managerName,
    required this.employmentStatus,
    required this.joinDate,
    this.dateOfBirth,
    this.gender,
    this.address,
    this.emergencyContactName,
    this.emergencyContactPhone,
    this.boundDeviceName,
  });

  factory PersonalProfile.fromJson(Map<String, dynamic> json) {
    return PersonalProfile(
      id: json['id'] as String,
      employeeCode: json['employee_code'] as String,
      email: json['email'] as String,
      role: json['role'] as String,
      fullName: json['full_name'] as String,
      phone: json['phone'] as String?,
      avatarUrl: json['avatar_url'] as String?,
      jobTitle: json['job_title'] as String,
      departmentName: json['department_name'] as String,
      officeName: json['office_name'] as String,
      officeAddress: json['office_address'] as String,
      shiftName: json['shift_name'] as String,
      shiftStartTime: json['shift_start_time'] as String,
      shiftEndTime: json['shift_end_time'] as String,
      managerName: json['manager_name'] as String?,
      employmentStatus: json['employment_status'] as String,
      joinDate: json['join_date'] as String,
      dateOfBirth: json['date_of_birth'] as String?,
      gender: json['gender'] as String?,
      address: json['address'] as String?,
      emergencyContactName: json['emergency_contact_name'] as String?,
      emergencyContactPhone: json['emergency_contact_phone'] as String?,
      boundDeviceName: json['bound_device_name'] as String?,
    );
  }
}
